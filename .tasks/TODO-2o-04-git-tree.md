# Task: 2O etap 2 — drzewo gałęzi, zależności, zmiany, CI, konflikty, sprzątanie
Status: IN_PROGRESS
Target Branch: feat/2o-git-tree

## 1. Objective & Scope
- Zakładka „Git” w projekcie: drzewo gałęzi ułożone według bazy (od czego gałąź odchodzi), ahead/behind, worktree, powiązane zadanie.
- Szczegóły gałęzi: lista commitów z typem (Conventional Commits), co zmienia (diffstat), tytuł kroku z planu, jeśli to gałąź `2o/*`.
- Kolejka scalania: w pracy / do przeglądu / konflikt / scalone. Konflikty liczone bez dotykania drzewa roboczego (`git merge-tree`).
- GitHub (gdy włączony w projekcie i `gh` dostępne): pull requesty i status CI przy gałęziach.
- Sprzątanie scalonych gałęzi `2o/*` i ich worktree — tylko po potwierdzeniu, tylko bezpieczne komendy.
- Poza zakresem: scalanie, rebase, push, graf wszystkich commitów (linie/lanes) — może później.

## 2. Architecture & Data Contracts
Pliki: `src-tauri/src/git/{run.rs, conventional.rs, branches.rs, worktrees.rs, base.rs, commits.rs, conflicts.rs, github.rs, snapshot.rs, cleanup.rs}`,
`src-tauri/tests/git_repo.rs` (+ helper tworzący tymczasowe repo), `src-tauri/tests/fixtures/gh_prs.json`, zmiany `commands.rs`;
`src/lib/api/git.ts`, `src/lib/logic/{branchTree.ts, mergeQueue.ts}` + testy, `src/lib/stores/git.svelte.ts`,
`src/lib/components/git/{GitView.svelte, BranchTree.svelte, BranchRow.svelte, BranchDetail.svelte, MergeQueue.svelte, CleanupDialog.svelte}`,
`src/lib/components/projects/ProjectTabs.svelte`.

Rust:
```rust
pub fn run_git_status(cwd: &Path, args: &[&str]) -> Result<(i32, String, String), GitError>; // kod wyjścia, stdout, stderr
pub struct CommitInfo { pub hash: String, pub short: String, pub subject: String, pub author: String, pub time_ms: u64,
    pub kind: Option<String>, pub scope: Option<String>, pub breaking: bool }
pub fn parse_conventional(subject: &str) -> (Option<String>, Option<String>, bool); // "feat(api)!: x" → (feat, api, true)
pub enum BaseSource { Registry, Heuristic, None }
pub enum ConflictState { Clean, Conflicts { files: Vec<String> }, Unknown }
pub struct TaskLink { pub plan_slug: String, pub step: u32, pub step_title: Option<String> }
pub struct BranchInfo { pub name: String, pub head: String, pub is_current: bool, pub upstream: Option<String>,
    pub ahead_upstream: u32, pub behind_upstream: u32, pub base: Option<String>, pub base_source: BaseSource,
    pub ahead_base: u32, pub behind_base: u32, pub merged_into_base: bool, pub worktree_path: Option<String>,
    pub last_commit: CommitInfo, pub task: Option<TaskLink>, pub conflict: ConflictState }
pub struct WorktreeInfo { pub path: String, pub branch: Option<String>, pub head: String, pub is_main: bool }
pub struct FileStat { pub path: String, pub insertions: u32, pub deletions: u32 }
pub struct DiffStat { pub files: Vec<FileStat>, pub insertions: u32, pub deletions: u32 }
pub struct RepoSnapshot { pub default_branch: String, pub branches: Vec<BranchInfo>, pub worktrees: Vec<WorktreeInfo>,
    pub dirty: bool, pub warnings: Vec<String>, pub taken_at_ms: u64 }
pub struct PrInfo { pub number: u32, pub title: String, pub head: String, pub base: String, pub url: String, pub checks: String /* pending|success|failure|none */ }
pub struct CleanupItem { pub branch: String, pub worktree_path: Option<String> }
pub struct CleanupResult { pub branch: String, pub ok: bool, pub message: String }
```
Zasady:
- Gałęzie: `git for-each-ref refs/heads --format=%(refname:short)%00%(objectname)%00%(upstream:short)%00%(upstream:track,nobracket)`; parsowanie w czystej funkcji testowanej na stringach.
- Worktree: `git worktree list --porcelain` (czysta funkcja parsująca).
- Domyślna gałąź: `origin/HEAD` → `main` → `master` → bieżąca.
- Baza: najpierw rejestr worktree 2O (`Registry`); inaczej spośród kandydatów (domyślna, `develop`, `feat/*`, `fix/*`, `release/*`, target branches planów; max 30)
  gałąź z najmniejszym `rev-list --count merge-base..branch`, z pominięciem kandydatów, dla których `branch` jest przodkiem; remis → domyślna, potem target branch planu.
- Ahead/behind: `rev-list --left-right --count base...branch`. Scalona: `merge-base --is-ancestor branch base`.
- Commity: `git log base..branch -n 100`; diff: `git diff --numstat base...branch`.
- Konflikty: `git merge-tree --write-tree --name-only base branch` → kod 0 = Clean, 1 = Conflicts (pliki z wyjścia), inny = Unknown.
- GitHub: `gh pr list --state open --limit 50 --json number,title,headRefName,baseRefName,url,statusCheckRollup`; brak `gh`/logowania → ostrzeżenie, nie błąd.
- Snapshot cache'owany po zestawie SHA głów gałęzi; konflikty i bazy liczone tylko dla zmienionych gałęzi.
- Sprzątanie: kandydaci = gałęzie `2o/*` scalone do bazy; wykonanie: `git worktree remove <path>` (bez `--force`) → `git branch -d <branch>` → usunięcie z rejestru. Błąd jednej pozycji nie przerywa reszty.

Komendy: `git_snapshot(project_id)`, `git_branch_commits(project_id, branch)`, `git_branch_diff(project_id, branch)`, `github_prs(project_id)`,
`git_cleanup_candidates(project_id) -> Vec<CleanupItem>`, `git_cleanup_run(project_id, items) -> Vec<CleanupResult>`.
Odświeżanie: przy wejściu w zakładkę, przycisk, co 30 s gdy zakładka widoczna, po zdarzeniu wyjścia sesji Task.

TS: `buildTree(branches) -> TreeNode[]` (dzieci według `base`; gałęzie bez bazy pod korzeniem „No base”; cykle przerywane),
`queueColumns(branches, plans, sessions) -> { working, review, conflict, merged }` (working = sesja Task działa; review = krok `done_in_branch` i Clean; conflict = Conflicts; merged = `merged_into_base`).

Nowe zależności: none.

### Dopasowanie do kodu po etapie 1c (przed krokiem 1, nadrzędne wobec opisu wyżej)
- Projekt ma repozytoria: folder projektu i submoduły (`plan::repos::plan_repos`). Zakładka Git ma wybór repozytorium;
  komendy dostają `repo` (`""` = folder projektu): `git_repos(project_id) -> Vec<String>`, `git_snapshot(project_id, repo)`,
  `git_branch_commits(project_id, repo, branch)`, `git_branch_diff(project_id, repo, branch)`, `github_prs(project_id, repo)`,
  `git_cleanup_candidates(project_id, repo)`, `git_cleanup_run(project_id, repo, items)`. Domyślnie wybrane repo z największą liczbą gałęzi `2o/*`.
- `TaskLink { plan_id, step, step_title }` (plan id jak w 1c: `<slug>` lub `<repo>/<slug>`); rejestr worktree dopasowany po `project_id` + `repo` + `branch`.
- Komendy w `src-tauri/src/commands/git.rs` (katalog `commands/` zamiast `commands.rs`); typy TS w `src/lib/types-git.ts`.
- `run_git_status` obok istniejącego `run_git` w `src-tauri/src/git/run.rs` (bez okna konsoli).
- Zakładka „Git” obok „Board / Terminals” w `ProjectBar.svelte` (`ps.view = "git"`), bez zaślepki „Deployments” (przyjdzie w etapie 3).
- Rejestr worktree dostaje `remove(project_id, branch)` dla sprzątania.
- Agenci przy krokach to tylko wskazówka; etap buduje Claude Opus w jednej sesji.

## 3. Atomic Implementation Steps
- [x] **Step 1:** `run_git_status` i `parse_conventional` + testy (typ, zakres, `!`, `BREAKING CHANGE` w temacie, temat bez typu). — `src-tauri/src/git/run.rs`, `src-tauri/src/git/conventional.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml git::conventional`
- [x] **Step 2:** Parsowanie gałęzi i worktree (czyste funkcje + testy na przykładowym wyjściu, w tym gałąź bez upstream i odłączony HEAD). — `src-tauri/src/git/branches.rs`, `src-tauri/src/git/worktrees.rs`
  - *Agent:* gemini
  - *Depends on:* none
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml -- git::branches git::worktrees`
- [x] **Step 3:** Helper tymczasowego repo + domyślna gałąź + wykrywanie bazy; test: `main` → `feat/a` → `2o/a/step-1` (z rejestru) i `feat/b` od `main` (heurystyka). — `src-tauri/src/git/base.rs`, `src-tauri/tests/git_repo.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 1, 2
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo base`
- [x] **Step 4:** Commity, diffstat, ahead/behind, scalona + testy w tymczasowym repo. — `src-tauri/src/git/commits.rs`, `src-tauri/tests/git_repo.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo commits`
- [x] **Step 5:** Konflikty przez `merge-tree` + test (dwie gałęzie zmieniające tę samą linię → Conflicts z nazwą pliku; rozłączne zmiany → Clean). — `src-tauri/src/git/conflicts.rs`, `src-tauri/tests/git_repo.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 3
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo conflicts`
- [x] **Step 6:** GitHub: parser JSON `gh pr list` (fixture, mapowanie `statusCheckRollup` na pending/success/failure/none) + wywołanie z obsługą braku `gh`. — `src-tauri/src/git/github.rs`, `src-tauri/tests/fixtures/gh_prs.json`
  - *Agent:* gemini
  - *Depends on:* 1
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml git::github`
- [x] **Step 7:** `RepoSnapshot` (złożenie, powiązanie z rejestrem worktree i tytułami kroków z planów, cache po SHA) + komendy odczytu. — `src-tauri/src/git/snapshot.rs`, `src-tauri/src/commands.rs`
  - *Agent:* claude-sonnet
  - *Depends on:* 4, 5, 6
  - *Verify:* `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`
- [x] **Step 8:** Sprzątanie + test: scalona gałąź `2o/*` z worktree znika; niescalona nie jest kandydatem; worktree z niezacommitowanymi zmianami → wynik `ok: false`, nic nie usunięte. — `src-tauri/src/git/cleanup.rs`, `src-tauri/src/commands.rs`, `src-tauri/tests/git_repo.rs`
  - *Agent:* claude-opus-high
  - *Depends on:* 7
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo cleanup`
- [x] **Step 9:** Typy TS, API, store, `branchTree.ts` i `mergeQueue.ts` + testy. — `src/lib/types.ts`, `src/lib/api/git.ts`, `src/lib/stores/git.svelte.ts`, `src/lib/logic/branchTree.ts`, `src/lib/logic/mergeQueue.ts`
  - *Agent:* gemini
  - *Depends on:* 7
  - *Verify:* `npm run check && npm test`
- [x] **Step 10:** Zakładki projektu (Tasks / Git / Deployments — ostatnia jako zaślepka), `GitView` z `BranchTree`/`BranchRow` (wcięcia wg bazy, znaczniki: bieżąca, ahead/behind, worktree, zadanie w kolorze agenta, konflikt, PR + CI, scalona) i `BranchDetail` (commity z kolorowym typem, diffstat, tytuł kroku). — `src/lib/components/git/*`, `src/lib/components/projects/ProjectTabs.svelte`, `src/lib/components/projects/ProjectView.svelte`
  - *Agent:* claude-sonnet
  - *Depends on:* 9
  - *Verify:* `npm run check && npm run build`
- [x] **Step 11:** `MergeQueue` (4 kolumny: Working / Review / Conflict / Merged) i `CleanupDialog` (lista kandydatów z zaznaczaniem, jasny opis co zostanie usunięte, wyniki per pozycja). — `src/lib/components/git/MergeQueue.svelte`, `src/lib/components/git/CleanupDialog.svelte`
  - *Agent:* gemini
  - *Depends on:* 10
  - *Verify:* `npm run check && npm run build`
- [x] **Step 12:** Pełna weryfikacja. — całe repo
  - *Agent:* claude-sonnet
  - *Depends on:* 8, 11
  - *Verify:* `npm run verify`

### Rewizja 1: graf commitów (prośba człowieka po pierwszej wersji)
Zamiast listy z wcięciami: graficzne drzewo jak w kliencie git — główna gałąź jako pionowa linia, gałęzie odchodzą od niej
w swoich torach (lanes), scalenia wracają liniami; lista zostaje jako drugi widok.

- [x] **Step 13:** `git log --branches --topo-order -n 300 --decorate-refs=refs/heads --format=%H%x00%P%x00%D%x00…` → `GraphCommit { hash, short, parents, refs, subject, author, time_ms, kind }`
  (czysta funkcja parsująca + test na tymczasowym repo) i komenda `git_graph(project_id, repo)`. — `src-tauri/src/git/graph.rs`, `src-tauri/src/commands/git.rs`, `tests/git_repo/graph.rs`
  - *Depends on:* 12
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo graph`
- [x] **Step 14:** Układ torów: commity od najnowszych, tor 0 zarezerwowany dla domyślnej gałęzi, każda krawędź dziecko→rodzic ma tor, którym biegnie;
  rodzice spoza listy biegną do dołu; testy (liniowa historia, gałąź i scalenie, dwie gałęzie z jednego punktu, brak rodzica). — `src/lib/logic/graphLayout.ts` + test
  - *Depends on:* 13
  - *Verify:* `npm test`
- [x] **Step 15:** Widok „Graph” (domyślny) obok „List” w zakładce Git: SVG z liniami w kolorach torów, kropki commitów, etykiety gałęzi (klik → szczegóły),
  temat, autor, czas. — `src/lib/components/git/{GitGraph,GraphRow}.svelte`, `GitView.svelte`, `src/lib/stores/git.svelte.ts`, `src/app.css`
  - *Depends on:* 14
  - *Verify:* `npm run verify`

### Rewizja 2: połączenie z GitHubem, konflikty między zadaniami, repo demo (prośba człowieka przed testem DoD)
- [x] **Step 16:** Stan połączenia z GitHubem: `GitHubStatus { state: off|noRemote|noCli|signedOut|connected, remote: Option<"owner/name"> }`
  z `git remote -v` (adresy https, ssh i `git@github.com:`) i kodu wyjścia `gh auth status --hostname github.com` (wyjście nie jest czytane ani zapisywane);
  komenda `github_status(project_id, repo)`; znacznik w pasku zakładki Git z podpowiedzią, co zrobić. — `src-tauri/src/git/github_status.rs`, `commands/git.rs`, `GitToolbar.svelte`, store, typy
  - *Depends on:* 15
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml github_status`
- [x] **Step 17:** Konflikty między zadaniami: pary gałęzi o tej samej bazie, obie z własnymi commitami i nie scalone (max 40 par),
  `git merge-tree` między nimi (cache po głowach) → `BranchInfo.conflicts_with: Vec<SiblingConflict { branch, files }>`;
  znacznik w liście, grafie i szczegółach („Conflicts with X once one of them is merged”). — `src-tauri/src/git/siblings.rs`, `snapshot.rs`, `tests/git_repo/siblings.rs`, front
  - *Depends on:* 16
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo siblings`
- [x] **Step 18:** Skrypt repo demo do ręcznego testu DoD: gałęzie scalone w przeszłości, aktywne, piętrowe, konflikt z bazą, konflikt dwóch kroków,
  scalony krok z worktree (do sprzątania), plan `.tasks/demo.plan.json`, bez zdalnego repo. — `scripts/make-git-demo.sh`
  - *Depends on:* 17
  - *Verify:* `sh scripts/make-git-demo.sh "$TEMP/2o-demo-check" && overture-orchestra.exe --check-plan` (ręcznie)

### Rewizja 3: poprawki po teście na repo demo + „Fix in terminal…” (prośba człowieka)
- [x] **Step 19:** Kolejka: kolumna „Open” (gałąź z bazą i własnymi commitami, bez sesji, krok nie zrobiony); zderzenie z inną gałęzią oznaczone w każdej kolumnie. — `src/lib/logic/mergeQueue.ts` + test, `MergeQueue.svelte`
  - *Depends on:* 18
  - *Verify:* `npm test`
- [ ] **Step 20:** Znacznik GitHub: brak zdalnego repo GitHub ma pierwszeństwo przed „wyłączony w projekcie”. — `src-tauri/src/git/github_status.rs`
  - *Depends on:* 19
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml github_status`
- [ ] **Step 21:** Szczegóły scalonej gałęzi: commit na bazie, który ją wniósł (`rev-list --first-parent --ancestry-path`), i jej wniesione commity (`M^1..head`);
  przewinięcie (fast-forward) opisane osobno; komenda `git_branch_merged`. — `src-tauri/src/git/merged.rs`, `tests/git_repo/merged.rs`, `BranchDetail.svelte`
  - *Depends on:* 20
  - *Verify:* `cargo test --manifest-path src-tauri/Cargo.toml --test git_repo merged`
- [ ] **Step 22:** „Fix in terminal…” przy konflikcie z bazą: wybór agenta, folder gałęzi (jej worktree; folder repo, gdy to bieżąca gałąź; inaczej nowy worktree
  `<worktreeRoot>/<projekt>/fix/<gałąź>`), sesja agenta bez polecenia, a polecenie naprawy (jedna linia) wpisane przy pierwszym „czeka na Ciebie” **bez Enter**
  i skopiowane do schowka. Przy zderzeniu dwóch gałęzi tylko podpowiedź (scal jedną, potem napraw drugą). — `src-tauri/src/git/fix.rs`, `src-tauri/src/launch/`, `commands/git_cleanup.rs`, front
  - *Depends on:* 21
  - *Verify:* `npm run verify`

## 4. Definition of Done
- `npm run verify` przechodzi.
- Testy na prawdziwych tymczasowych repo: baza (rejestr i heurystyka), commity, ahead/behind, scalona, konflikty, sprzątanie (w tym odmowa przy brudnym worktree).
- Ręcznie: projekt z kilkoma gałęziami 2O pokazuje poprawne drzewo; konflikt dwóch zadań widoczny przed scaleniem; projekt bez GitHuba działa bez błędów.

## 5. Open Questions
- (none)
