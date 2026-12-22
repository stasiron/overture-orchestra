use super::super::remote::tests::{commit, git, team};
use super::*;

const HASHES: &str = "N... 100644 100644 100644 aaa bbb";

fn file(path: &str, staged: Option<char>, unstaged: Option<char>) -> ChangedFile {
    ChangedFile {
        path: path.into(),
        staged,
        unstaged,
        ..ChangedFile::default()
    }
}

#[test]
fn parses_every_kind_of_entry() {
    let out = [
        "# branch.oid aaa".into(),
        "# branch.head main".into(),
        "# branch.upstream origin/main".into(),
        "# branch.ab +2 -3".into(),
        format!("1 .M {HASHES} changed.txt"),
        format!("1 A. {HASHES} added.txt"),
        format!("1 MM {HASHES} zażółć gęślą jaźń.txt"),
        format!("2 R. {HASHES} R100 new name.txt"),
        "1 old name.txt".into(),
        "u UU N... 100644 100644 100644 100644 a b c both sides.txt".into(),
        "? fresh file.txt".into(),
    ]
    .join("\0")
        + "\0";
    let s = parse_status(&out);
    assert_eq!(s.branch.as_deref(), Some("main"));
    assert_eq!(s.upstream.as_deref(), Some("origin/main"));
    assert_eq!((s.ahead, s.behind), (2, 3));
    let renamed = ChangedFile {
        // The old path looks like an entry and must not be read as one.
        old_path: Some("1 old name.txt".into()),
        ..file("new name.txt", Some('R'), None)
    };
    let conflict = ChangedFile {
        conflicted: true,
        ..file("both sides.txt", None, None)
    };
    let fresh = ChangedFile {
        untracked: true,
        ..file("fresh file.txt", None, None)
    };
    let expected = [
        file("changed.txt", None, Some('M')),
        file("added.txt", Some('A'), None),
        file("zażółć gęślą jaźń.txt", Some('M'), Some('M')),
        renamed,
        conflict,
        fresh,
    ];
    assert_eq!(s.files, expected);
}

#[test]
fn parses_detached_head_no_upstream_and_no_commits() {
    let detached = parse_status("# branch.oid aaa\0# branch.head (detached)\0");
    assert_eq!(detached, WorkStatus::default());
    let empty = parse_status("# branch.oid (initial)\0# branch.head main\0");
    assert_eq!(empty.branch.as_deref(), Some("main"));
    assert_eq!((empty.upstream, empty.ahead, empty.behind), (None, 0, 0));
}

#[test]
fn repository_without_commits() {
    let tmp = tempfile::tempdir().unwrap();
    git(tmp.path(), &["init", "-q", "-b", "main"]);
    std::fs::write(tmp.path().join("ą b.txt"), "a\n").unwrap();
    let s = work_status(tmp.path()).unwrap();
    assert_eq!(s.branch.as_deref(), Some("main"));
    assert!(!s.head_has_parent && !s.head_is_merge && !s.merging);
    assert_eq!((s.stashes, s.remotes.len()), (0, 0));
    assert_eq!(
        (s.files[0].path.as_str(), s.files[0].untracked),
        ("ą b.txt", true)
    );
}

#[test]
fn conflict_stash_and_merge_commit() {
    let (_tmp, mine, _mate) = team();
    git(&mine, &["branch", "-q", "--set-upstream-to", "origin/main"]);
    let s = work_status(&mine).unwrap();
    assert_eq!((s.upstream.as_deref(), s.ahead), (Some("origin/main"), 0));
    assert_eq!(s.remotes, ["origin"]);
    assert!(s.files.is_empty() && !s.head_has_parent);

    git(&mine, &["switch", "-q", "-c", "side"]);
    commit(&mine, "readme.md", "side\n");
    git(&mine, &["switch", "-q", "main"]);
    commit(&mine, "readme.md", "main\n");
    std::fs::write(mine.join("readme.md"), "later\n").unwrap();
    git(&mine, &["stash", "push", "-q"]);
    let (code, _, _) = run_git_status(&mine, &["merge", "side"]).unwrap();
    assert_ne!(code, 0);
    let s = work_status(&mine).unwrap();
    assert!(s.merging && s.head_has_parent && !s.head_is_merge);
    assert_eq!((s.stashes, s.ahead), (1, 1));
    assert!(s.files[0].conflicted && s.files[0].path == "readme.md");

    commit(&mine, "readme.md", "both\n");
    let s = work_status(&mine).unwrap();
    assert!(s.head_is_merge && !s.merging);

    git(&mine, &["switch", "-q", "--detach"]);
    assert_eq!(work_status(&mine).unwrap().branch, None);
}
