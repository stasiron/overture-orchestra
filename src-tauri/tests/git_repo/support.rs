//! Temporary repositories for the git tests.

use std::path::Path;

use overture_orchestra_lib::git::run_git;

pub fn git(dir: &Path, args: &[&str]) -> String {
    run_git(dir, args).unwrap_or_else(|e| panic!("{e}"))
}

pub fn commit(dir: &Path, file: &str, text: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", &format!("feat: {file}")]);
}

/// main → feat/a → 2o/a/step-1, feat/b from main, feat/c at main's commit.
pub fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", "test@example.com"]);
    git(d, &["config", "user.name", "2O test"]);
    commit(d, "readme.md", "hi\n");
    git(d, &["checkout", "-q", "-b", "feat/a"]);
    commit(d, "a.txt", "a\n");
    git(d, &["checkout", "-q", "-b", "2o/a/step-1"]);
    commit(d, "step.txt", "1\n");
    git(d, &["checkout", "-q", "main"]);
    git(d, &["checkout", "-q", "-b", "feat/b"]);
    commit(d, "b.txt", "b\n");
    git(d, &["checkout", "-q", "main"]);
    git(d, &["branch", "feat/c"]);
    dir
}
