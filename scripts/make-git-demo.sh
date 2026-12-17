#!/bin/sh
# Builds a small local repository (no remote) to try 2O's Git tab:
# - feat/login and fix/typo: merged into main in the past,
# - feat/theme: conflicts with main (both changed the colour),
# - feat/dashboard with 2o/demo/step-2 stacked on it,
# - 2o/demo/step-3 and 2o/demo/step-4: each merges cleanly alone, but they clash with each other,
# - 2o/demo/step-1: merged, with a worktree next to the folder (for "Clean up…"),
# - .tasks/demo.plan.json linking the step branches to plan steps.
# Usage: sh scripts/make-git-demo.sh <new folder>
set -e
dir="$1"
[ -n "$dir" ] || { echo "usage: sh $0 <new folder>"; exit 2; }
[ -e "$dir" ] && { echo "$dir already exists; pick a new folder"; exit 2; }
mkdir -p "$dir"
cd "$dir"

start=$(($(date +%s) - 30 * 86400))
n=0
at() {
  n=$((n + 1))
  GIT_AUTHOR_DATE="$((start + n * 43200)) +0000"
  GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"
  export GIT_AUTHOR_DATE GIT_COMMITTER_DATE
}
c() { # c <file> <text> <message>
  at
  mkdir -p "$(dirname "$1")"
  printf "$2" >"$1"
  git add "$1"
  git commit -q -m "$3"
}
m() { # m <branch> <message>: merge into the current branch, always with a merge commit
  at
  git merge -q --no-ff -m "$2" "$1"
}

git init -q -b main
git config user.name "2O demo"
git config user.email "demo@example.invalid"
c README.md "# Demo shop\n" "docs: readme"
c app.txt "title=Shop\ncolor=blue\n" "feat: app config"
c prices.txt "price=9\n" "feat: prices"

git checkout -q -b feat/login
c login.txt "form\n" "feat(login): login form"
c login.txt "form\nvalidation\n" "fix(login): validate the email"
git checkout -q main
m feat/login "Merge branch 'feat/login'"

git checkout -q -b fix/typo
c README.md "# Demo shop\n\nA tiny shop.\n" "docs: fix typo in readme"
git checkout -q main
m fix/typo "Merge branch 'fix/typo'"

git checkout -q -b feat/theme
c app.txt "title=Shop\ncolor=green\n" "feat(theme): green theme"
git checkout -q main
c app.txt "title=Shop\ncolor=red\n" "feat!: brand colour red"

c .tasks/demo.plan.json '{
  "version": 1,
  "title": "Demo shop: cart, dashboard and prices",
  "status": "in_progress",
  "targetBranch": "main",
  "goal": "Shows how 2O draws step branches, merges and conflicts.",
  "steps": [
    { "id": 1, "title": "Cart model", "task": "Add the cart model.", "agent": "claude-sonnet",
      "dependsOn": [], "files": ["cart.txt"], "done": true },
    { "id": 2, "title": "Dashboard filters", "task": "Add filters to the dashboard.", "agent": "gemini-neon",
      "dependsOn": [], "files": ["dashboard.txt"] },
    { "id": 3, "title": "Base price", "task": "Set the base price.", "agent": "claude-sonnet",
      "dependsOn": [1], "files": ["prices.txt"] },
    { "id": 4, "title": "Price with tax", "task": "Show the price with tax.", "agent": "claude-opus",
      "dependsOn": [1], "files": ["prices.txt", "tests.txt"] }
  ],
  "notes": "Demo repository made by scripts/make-git-demo.sh in the 2O repo."
}
' "chore: add demo plan"

git checkout -q -b 2o/demo/step-1
c cart.txt "cart\n" "feat(cart): cart model"
git checkout -q main
m 2o/demo/step-1 "Merge step 1: cart model"
git worktree add -q "../$(basename "$PWD").worktrees/step-1" 2o/demo/step-1

git checkout -q -b feat/dashboard
c dashboard.txt "charts\n" "feat(dashboard): charts"
git checkout -q -b 2o/demo/step-2
c dashboard.txt "charts\nfilters\n" "feat(dashboard): filters"

git checkout -q -b 2o/demo/step-3 main
c prices.txt "price=10\n" "feat(prices): base price 10"
git checkout -q -b 2o/demo/step-4 main
c prices.txt "price=12.30\n" "feat(prices): price with tax"
c tests.txt "tax ok\n" "test(prices): tax test"

git checkout -q main
echo "Demo repository ready: $PWD"
git branch -vv
