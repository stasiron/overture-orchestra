use overture_orchestra_lib::git::commits::{ahead_behind, branch_commits, diff_stat, is_merged};

use super::support::{commit, git, repo};

#[test]
fn commits_diff_ahead_behind_and_merged() {
    let dir = repo();
    let d = dir.path();
    let c = branch_commits(d, Some("feat/a"), "2o/a/step-1").unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(
        (c[0].subject.as_str(), c[0].kind.as_deref()),
        ("feat: step.txt", Some("feat"))
    );
    assert_eq!(branch_commits(d, None, "2o/a/step-1").unwrap().len(), 3);

    let s = diff_stat(d, "main", "2o/a/step-1").unwrap();
    let files: Vec<&str> = s.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(files, ["a.txt", "step.txt"]);
    assert_eq!((s.insertions, s.deletions), (2, 0));

    assert_eq!(ahead_behind(d, "main", "feat/b").unwrap(), (1, 0));
    commit(d, "main.txt", "m\n");
    assert_eq!(ahead_behind(d, "main", "feat/b").unwrap(), (1, 1));

    assert!(!is_merged(d, "feat/a", "main"));
    git(
        d,
        &["merge", "-q", "--no-ff", "-m", "merge feat/a", "feat/a"],
    );
    assert!(is_merged(d, "feat/a", "main"));
    assert!(!is_merged(d, "2o/a/step-1", "main"));
}
