use overture_orchestra_lib::git::merged::merged_info;

use super::support::{commit, git, repo};

#[test]
fn merged_branch_shows_the_merge_and_its_commits() {
    let dir = repo();
    let d = dir.path();
    git(
        d,
        &["merge", "-q", "--no-ff", "-m", "merge feat/b", "feat/b"],
    );
    commit(d, "later.txt", "x\n");
    let m = merged_info(d, "main", "feat/b").unwrap();
    assert_eq!(m.via.unwrap().subject, "merge feat/b");
    assert!(!m.fast_forward);
    let subjects: Vec<_> = m.commits.iter().map(|c| c.subject.as_str()).collect();
    assert_eq!(subjects, ["feat: b.txt"]);

    // feat/a fast-forwarded into main: no merge commit.
    git(d, &["checkout", "-q", "-b", "next", "feat/a"]);
    commit(d, "n.txt", "n\n");
    let ff = merged_info(d, "next", "feat/a").unwrap();
    assert!(ff.fast_forward && ff.commits.is_empty());
    assert_eq!(ff.via.unwrap().subject, "feat: n.txt");

    // Not merged at all: nothing.
    assert_eq!(merged_info(d, "main", "feat/a").unwrap().via, None);
}
