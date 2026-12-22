use overture_orchestra_lib::git::graph::graph_log;

use super::support::{git, repo};

#[test]
fn graph_has_every_branch_with_parents_children_first() {
    let dir = repo();
    let d = dir.path();
    git(
        d,
        &["merge", "-q", "--no-ff", "-m", "merge feat/b", "feat/b"],
    );
    let g = graph_log(d, false).unwrap();
    // readme, a, step, b, merge: feat/c sits on the readme commit.
    assert_eq!(g.len(), 5);
    let main = g
        .iter()
        .find(|c| c.refs.contains(&"main".to_string()))
        .unwrap();
    assert_eq!(main.parents.len(), 2);
    let root = g.last().unwrap();
    assert!(root.parents.is_empty());
    assert_eq!(root.refs, ["feat/c"]);
    for (i, c) in g.iter().enumerate() {
        for p in &c.parents {
            let at = g.iter().position(|x| &x.hash == p).unwrap();
            assert!(at > i, "parent listed before its child");
        }
    }
}
