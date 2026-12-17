use overture_orchestra_lib::git::conflicts::{merge_conflicts, ConflictState};

use super::support::{commit, git, repo};

#[test]
fn same_line_conflicts_separate_changes_do_not() {
    let dir = repo();
    let d = dir.path();
    // feat/b and feat/c both change the first line of readme.md.
    git(d, &["checkout", "-q", "feat/b"]);
    commit(d, "readme.md", "from b\n");
    git(d, &["checkout", "-q", "feat/c"]);
    commit(d, "readme.md", "from c\n");
    git(d, &["checkout", "-q", "main"]);
    assert_eq!(
        merge_conflicts(d, "feat/b", "feat/c"),
        ConflictState::Conflicts {
            files: vec!["readme.md".into()]
        }
    );
    assert_eq!(merge_conflicts(d, "main", "feat/a"), ConflictState::Clean);
    assert_eq!(
        merge_conflicts(d, "main", "no-such-branch"),
        ConflictState::Unknown
    );
}
