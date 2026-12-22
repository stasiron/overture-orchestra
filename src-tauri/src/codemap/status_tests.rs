use super::*;

fn write_graph(project: &Path, dir: &str, text: &str) {
    std::fs::create_dir_all(project.join(dir)).unwrap();
    std::fs::write(project.join(dir).join(GRAPH), text).unwrap();
}

fn graph(commit: &str) -> String {
    format!(
        r#"{{"nodes":[{{"id":"a"}}],"project":{{"name":"x","analyzedAt":"2026-12-21T10:00:00Z","gitCommitHash":"{commit}"}}}}"#
    )
}

fn commit(repo: &Path) -> String {
    let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let args = [&id[..], &["commit", "--allow-empty", "-m", "c"]].concat();
    run_git(repo, &args).unwrap();
    run_git(repo, &["rev-parse", "HEAD"]).unwrap()
}

#[test]
fn no_graph_and_broken_graph() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".ua")).unwrap();
    assert_eq!(map_status(dir.path()), MapStatus::default());
    write_graph(dir.path(), ".ua", "{ not json");
    let broken = map_status(dir.path());
    assert!(broken.exists);
    assert_eq!((broken.analyzed_at, broken.commits_behind), (None, None));
}

#[test]
fn counts_commits_since_the_analysis() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init"]).unwrap();
    let first = commit(dir.path());
    write_graph(dir.path(), ".ua", &graph(&first));
    assert_eq!(map_status(dir.path()).commits_behind, Some(0));
    commit(dir.path());
    commit(dir.path());
    let s = map_status(dir.path());
    assert_eq!(s.commits_behind, Some(2));
    assert_eq!(s.commit, Some(first));
    assert_eq!(s.analyzed_at.as_deref(), Some("2026-12-21T10:00:00Z"));
}

#[test]
fn unknown_or_unsafe_commit_is_none() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init"]).unwrap();
    commit(dir.path());
    for bad in ["0123456789abcdef0123456789abcdef01234567", "--all", "HEAD"] {
        write_graph(dir.path(), ".ua", &graph(bad));
        let s = map_status(dir.path());
        assert!(s.exists);
        assert_eq!(s.commits_behind, None, "{bad}");
    }
}

#[test]
fn the_legacy_folder_wins() {
    let dir = tempfile::tempdir().unwrap();
    write_graph(dir.path(), ".ua", &graph("aaaa"));
    write_graph(dir.path(), ".understand-anything", &graph("bbbb"));
    assert_eq!(map_status(dir.path()).commit.as_deref(), Some("bbbb"));
}
