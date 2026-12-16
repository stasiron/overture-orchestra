use std::path::Path;

use overture_orchestra_lib::git::run_git;
use overture_orchestra_lib::plan::parse_plan;
use overture_orchestra_lib::worktree::{branch_name, ensure_worktree, WorktreeRegistry};

fn git(dir: &Path, args: &[&str]) -> String {
    run_git(dir, args).unwrap_or_else(|e| panic!("{e}"))
}

/// A repo with one commit on `main` and the plan file.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", "test@example.com"]);
    git(d, &["config", "user.name", "2O test"]);
    std::fs::create_dir_all(d.join(".tasks")).unwrap();
    std::fs::write(d.join(".tasks/TODO-login.md"), "- [ ] **Step 1:** a\n").unwrap();
    git(d, &["add", "."]);
    git(d, &["commit", "-q", "-m", "init"]);
    dir
}

const PLAN: &str =
    "# Task: Login\nTarget Branch: feat/login\n- [ ] **Step 1:** a\n  - *Agent:* gemini\n";

#[test]
fn creates_then_reuses_a_step_worktree() {
    let repo = repo();
    git(repo.path(), &["branch", "feat/login"]);
    let data = tempfile::tempdir().unwrap();
    let reg = WorktreeRegistry::load(data.path().join("worktrees.json"));
    let plan = parse_plan(PLAN, "login", ".tasks/TODO-login.md");
    let root = data.path().join("wt");
    let (rec, warnings) = ensure_worktree(repo.path(), &root, &reg, "p1", &plan, 1).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(rec.branch, branch_name("login", 1));
    assert_eq!(rec.base, "feat/login");
    let wt = Path::new(&rec.path);
    assert!(wt.join(".tasks/TODO-login.md").is_file());
    assert_eq!(
        git(wt, &["rev-parse", "--abbrev-ref", "HEAD"]),
        "2o/login/step-1"
    );

    let (again, _) = ensure_worktree(repo.path(), &root, &reg, "p1", &plan, 1).unwrap();
    assert_eq!(again, rec);
    let list = git(repo.path(), &["worktree", "list"]);
    assert_eq!(list.lines().count(), 2);
}

#[test]
fn missing_target_branch_starts_from_the_current_one() {
    let repo = repo();
    let data = tempfile::tempdir().unwrap();
    let reg = WorktreeRegistry::load(data.path().join("worktrees.json"));
    let plan = parse_plan(PLAN, "login", ".tasks/TODO-login.md");
    let (rec, warnings) =
        ensure_worktree(repo.path(), &data.path().join("wt"), &reg, "p1", &plan, 1).unwrap();
    assert_eq!(rec.base, "main");
    assert_eq!(
        warnings,
        ["Target branch feat/login does not exist; the step starts from main"]
    );
}
