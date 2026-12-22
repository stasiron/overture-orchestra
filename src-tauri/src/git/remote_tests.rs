use std::path::{Path, PathBuf};

use super::super::fetch::fetch;
use super::super::graph::graph_log;
use super::*;

pub(in crate::git) fn git(dir: &Path, args: &[&str]) -> String {
    run_git(dir, args).unwrap_or_else(|e| panic!("{e}"))
}

fn init(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    for (key, value) in [
        ("user.email", "test@example.com"),
        ("user.name", "Kolega"),
        ("core.autocrlf", "false"),
        ("credential.helper", ""),
    ] {
        git(dir, &["config", key, value]);
    }
}

pub(in crate::git) fn commit(dir: &Path, file: &str, text: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", &format!("feat: {file}")]);
}

/// A bare server with `main` and two clones of it: (temp folder, mine, the teammate's).
pub(in crate::git) fn team() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    git(
        tmp.path(),
        &["init", "-q", "--bare", "-b", "main", "server"],
    );
    let (mine, mate) = (tmp.path().join("mine"), tmp.path().join("mate"));
    for d in [&mate, &mine] {
        init(d);
        git(d, &["remote", "add", "origin", "../server"]);
    }
    commit(&mate, "readme.md", "hi\n");
    git(&mate, &["push", "-q", "origin", "main"]);
    fetch(&mine).unwrap();
    git(
        &mine,
        &["merge", "-q", "--ff-only", "refs/remotes/origin/main"],
    );
    (tmp, mine, mate)
}

pub(in crate::git) fn push_branch(mate: &Path, name: &str, file: &str, text: &str) {
    git(mate, &["switch", "-q", "-c", name, "main"]);
    commit(mate, file, text);
    git(mate, &["push", "-q", "origin", name]);
}

fn names(o: &RemoteOverview) -> Vec<&str> {
    let mut n: Vec<_> = o.branches.iter().map(|b| b.name.as_str()).collect();
    n.sort_unstable();
    n
}

#[test]
fn teammate_branch_appears_after_fetch_and_goes_when_deleted() {
    let (_tmp, mine, mate) = team();
    let head = git(&mine, &["rev-parse", "HEAD"]);
    push_branch(&mate, "feat/x", "x.txt", "x\n");
    assert_eq!(names(&remote_overview(&mine).unwrap()), ["main"]);
    fetch(&mine).unwrap();
    let o = remote_overview(&mine).unwrap();
    assert_eq!(names(&o), ["feat/x", "main"]);
    assert!(o.last_fetch_ms.is_some());
    // No origin/HEAD in this clone.
    assert_eq!(o.base.as_deref(), Some("refs/remotes/origin/main"));
    let x = o.branches.iter().find(|b| b.name == "feat/x").unwrap();
    assert_eq!(x.ref_name, "refs/remotes/origin/feat/x");
    assert_eq!((x.remote.as_str(), x.local.as_deref()), ("origin", None));
    assert_eq!((x.ahead_base, x.behind_base, x.merged), (1, 0, false));
    assert_eq!(x.last_commit.author, "Kolega");
    // Fetch changed neither my branch nor my files.
    assert_eq!(git(&mine, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&mine, &["status", "--porcelain"]), "");

    git(&mate, &["push", "-q", "origin", "--delete", "feat/x"]);
    fetch(&mine).unwrap();
    assert_eq!(names(&remote_overview(&mine).unwrap()), ["main"]);
}

#[test]
fn base_from_origin_head_merged_and_local() {
    let (_tmp, mine, mate) = team();
    push_branch(&mate, "dev", "d.txt", "d\n");
    fetch(&mine).unwrap();
    let (head, dev) = ("refs/remotes/origin/HEAD", "refs/remotes/origin/dev");
    git(&mine, &["symbolic-ref", head, dev]);
    git(&mine, &["branch", "-q", "--track", "my-dev", "origin/dev"]);
    let o = remote_overview(&mine).unwrap();
    assert_eq!(o.base.as_deref(), Some(dev));
    // origin/HEAD itself is not a branch.
    assert_eq!(names(&o), ["dev", "main"]);
    let of = |n: &str| o.branches.iter().find(|b| b.name == n).unwrap();
    assert_eq!(of("dev").local.as_deref(), Some("my-dev"));
    assert!(!of("dev").merged);
    // Same name without tracking, and one commit behind dev.
    assert_eq!(of("main").local.as_deref(), Some("main"));
    assert_eq!((of("main").behind_base, of("main").merged), (1, true));
    // origin/HEAD left pointing at a deleted branch.
    git(&mine, &["symbolic-ref", head, "refs/remotes/origin/gone"]);
    let o = remote_overview(&mine).unwrap();
    assert_eq!(o.base.as_deref(), Some("refs/remotes/origin/main"));
}

#[test]
fn no_server_and_no_commits_are_empty() {
    let tmp = tempfile::tempdir().unwrap();
    init(tmp.path());
    let empty = RemoteOverview::default();
    assert_eq!(remote_overview(tmp.path()).unwrap(), empty);
    assert_eq!(graph_log(tmp.path(), true).unwrap(), []);
    commit(tmp.path(), "a.txt", "a\n");
    assert_eq!(remote_overview(tmp.path()).unwrap(), empty);
}

#[test]
fn remote_names_with_slashes() {
    let split = |r, known: &[&str]| split_ref(r, known).map(|(a, b)| format!("{a}|{b}"));
    let known = ["team", "team/fork"];
    let of = |r| split(r, &known).unwrap();
    assert_eq!(of("refs/remotes/team/fork/x"), "team/fork|x");
    assert_eq!(of("refs/remotes/team/forked"), "team|forked");
    assert_eq!(of("refs/remotes/old/a/b"), "old|a/b");
}
