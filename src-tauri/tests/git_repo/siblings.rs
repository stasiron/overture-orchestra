use overture_orchestra_lib::git::conflicts::ConflictState;
use overture_orchestra_lib::git::snapshot::{take_snapshot, SnapshotCache, SnapshotInput};

use super::support::{commit, git, repo};

#[test]
fn two_steps_from_one_base_that_touch_the_same_line_conflict() {
    let dir = repo();
    let d = dir.path();
    // feat/old forked before main changed readme.md and changes it too: its conflict is with main only.
    git(d, &["checkout", "-q", "-b", "feat/old", "main"]);
    commit(d, "readme.md", "old\n");
    git(d, &["checkout", "-q", "main"]);
    commit(d, "readme.md", "new\n");
    git(d, &["checkout", "-q", "-b", "2o/x/step-1", "main"]);
    commit(d, "same.txt", "one\n");
    git(d, &["checkout", "-q", "-b", "2o/x/step-2", "main"]);
    commit(d, "same.txt", "two\n");
    git(d, &["checkout", "-q", "main"]);
    let input = SnapshotInput {
        dir: d,
        repo: "",
        records: &[],
        plans: &[],
        now_ms: 0,
    };
    let cache = SnapshotCache::default();
    for _ in 0..2 {
        // The second pass comes from the cache.
        let s = take_snapshot(&input, &cache).unwrap();
        let b = |n: &str| s.branches.iter().find(|b| b.name == n).unwrap().clone();
        let one = b("2o/x/step-1");
        assert_eq!(one.base.as_deref(), Some("main"));
        assert_eq!(one.conflicts_with.len(), 1);
        assert_eq!(one.conflicts_with[0].branch, "2o/x/step-2");
        assert_eq!(one.conflicts_with[0].files, ["same.txt"]);
        assert_eq!(b("2o/x/step-2").conflicts_with[0].branch, "2o/x/step-1");
        // feat/b adds its own file: clean with both.
        assert!(b("feat/b").conflicts_with.is_empty());
        let old = b("feat/old");
        assert!(matches!(old.conflict, ConflictState::Conflicts { .. }));
        assert!(old.conflicts_with.is_empty(), "{:?}", old.conflicts_with);
    }
}
