//! Git module tests on real temporary repositories.

use std::collections::HashMap;
use std::path::Path;

use overture_orchestra_lib::git::base::{candidates, default_branch, detect_base, BaseSource};
use overture_orchestra_lib::git::{list_branches, run_git};

fn git(dir: &Path, args: &[&str]) -> String {
    run_git(dir, args).unwrap_or_else(|e| panic!("{e}"))
}

fn commit(dir: &Path, file: &str, text: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", &format!("feat: {file}")]);
}

/// main → feat/a → 2o/a/step-1, feat/b from main, feat/c at main's commit.
fn repo() -> tempfile::TempDir {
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

#[test]
fn base_from_registry_and_heuristic() {
    let dir = repo();
    let d = dir.path();
    let raw = list_branches(d).unwrap();
    let names: Vec<String> = raw.iter().map(|b| b.name.clone()).collect();
    let heads: HashMap<String, String> = raw
        .iter()
        .map(|b| (b.name.clone(), b.head.clone()))
        .collect();
    let default = default_branch(d, &names, Some("main"));
    assert_eq!(default, "main");
    let cands = candidates(&names, &default, &[]);
    let base = |b: &str, reg: Option<&str>| detect_base(d, b, reg, &cands, &default, &heads);

    assert_eq!(base("main", None), (None, BaseSource::None));
    assert_eq!(
        base("2o/a/step-1", Some("feat/a")),
        (Some("feat/a".into()), BaseSource::Registry)
    );
    assert_eq!(
        base("2o/a/step-1", None),
        (Some("feat/a".into()), BaseSource::Heuristic)
    );
    assert_eq!(
        base("feat/a", None),
        (Some("main".into()), BaseSource::Heuristic)
    );
    assert_eq!(
        base("feat/b", None),
        (Some("main".into()), BaseSource::Heuristic)
    );
    assert_eq!(
        base("feat/c", None),
        (Some("main".into()), BaseSource::Heuristic)
    );
    // A registry base that no longer exists falls back to the guess.
    assert_eq!(
        base("feat/b", Some("deleted")),
        (Some("main".into()), BaseSource::Heuristic)
    );
}
