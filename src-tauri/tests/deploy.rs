//! Deployments on real temporary repositories.

use std::path::Path;
use std::process::Command;

use overture_orchestra_lib::deploy::tags::list_tags;

/// Base of the test dates (git rejects small timestamps).
pub const T0: u64 = 1_700_000_000;

/// git with fixed dates, so the order of tags is known.
fn git_at(dir: &Path, time: u64, args: &[&str]) -> String {
    let date = format!("{} +0000", T0 + time);
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit(dir: &Path, time: u64, file: &str) -> String {
    std::fs::write(dir.join(file), file).unwrap();
    git_at(dir, time, &["add", "."]);
    git_at(dir, time, &["commit", "-q", "-m", &format!("feat: {file}")]);
    git_at(dir, time, &["rev-parse", "HEAD"])
}

pub fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git_at(d, 1, &["init", "-q", "-b", "main"]);
    git_at(d, 1, &["config", "user.email", "test@example.com"]);
    git_at(d, 1, &["config", "user.name", "2O test"]);
    dir
}

#[test]
fn tags_light_and_annotated_newest_first() {
    let dir = repo();
    let d = dir.path();
    let c1 = commit(d, 1_000, "a.txt");
    git_at(d, 1_000, &["tag", "v1"]);
    let c2 = commit(d, 2_000, "b.txt");
    git_at(d, 3_000, &["tag", "-a", "v2", "-m", "Release 2"]);
    let tags = list_tags(d, 10).unwrap();
    let names: Vec<_> = tags.iter().map(|t| t.git_ref.clone().unwrap()).collect();
    assert_eq!(names, ["v2", "v1"]);
    assert_eq!(tags[0].sha.as_deref(), Some(c2.as_str()));
    assert_eq!(tags[0].created_ms, (T0 + 3_000) * 1000);
    assert_eq!(tags[0].description.as_deref(), Some("Release 2"));
    assert_eq!(tags[1].sha.as_deref(), Some(c1.as_str()));
    assert_eq!(list_tags(d, 1).unwrap().len(), 1);
}
