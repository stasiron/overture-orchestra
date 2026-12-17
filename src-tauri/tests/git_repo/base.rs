use std::collections::HashMap;

use overture_orchestra_lib::git::base::{candidates, default_branch, detect_base, BaseSource};
use overture_orchestra_lib::git::list_branches;

use super::support::repo;

#[test]
fn base_from_registry_and_heuristic() {
    let dir = repo();
    let d = dir.path();
    let raw = list_branches(d).unwrap();
    let names: Vec<String> = raw.iter().map(|b| b.name.clone()).collect();
    let heads: HashMap<String, String> = raw
        .iter()
        .map(|b| (b.name.clone(), b.head.clone()))
        .collect();
    let default = default_branch(d, &names, Some("main"));
    assert_eq!(default, "main");
    let cands = candidates(&names, &default, &[]);
    let base = |b: &str, reg: Option<&str>| detect_base(d, b, reg, &cands, &default, &heads);

    assert_eq!(base("main", None), (None, BaseSource::None));
    assert_eq!(
        base("2o/a/step-1", Some("feat/a")),
        (Some("feat/a".into()), BaseSource::Registry)
    );
    assert_eq!(
        base("2o/a/step-1", None),
        (Some("feat/a".into()), BaseSource::Heuristic)
    );
    assert_eq!(
        base("feat/a", None),
        (Some("main".into()), BaseSource::Heuristic)
    );
    assert_eq!(
        base("feat/b", None),
        (Some("main".into()), BaseSource::Heuristic)
    );
    assert_eq!(
        base("feat/c", None),
        (Some("main".into()), BaseSource::Heuristic)
    );
    // A registry base that no longer exists falls back to the guess.
    assert_eq!(
        base("feat/b", Some("deleted")),
        (Some("main".into()), BaseSource::Heuristic)
    );
}
