use overture_orchestra_lib::git::fix::fix_dir;
use overture_orchestra_lib::git::list_worktrees;

use super::support::repo;

#[test]
fn fix_dir_uses_the_branch_folder_or_adds_a_worktree() {
    let dir = repo();
    let d = dir.path();
    let root = tempfile::tempdir().unwrap();
    let wts = list_worktrees(d).unwrap();
    // main is checked out in the repository folder itself.
    assert_eq!(fix_dir(d, &wts, "main", root.path(), "main").unwrap(), d);
    let made = fix_dir(d, &wts, "feat/b", root.path(), "feat-b").unwrap();
    assert_eq!(made, root.path().join("feat-b"));
    assert!(made.join("b.txt").is_file());
    // Next time the branch has its worktree.
    let wts = list_worktrees(d).unwrap();
    let again = fix_dir(d, &wts, "feat/b", root.path(), "other").unwrap();
    assert!(again.ends_with("feat-b"), "{again:?}");
}
