use super::*;

#[test]
fn candidates_are_filtered_ordered_and_unique() {
    let b: Vec<String> = [
        "main",
        "feat/a",
        "2o/a/step-1",
        "develop",
        "wip",
        "release/1",
    ]
    .map(String::from)
    .to_vec();
    let c = candidates(&b, "main", &["wip".into(), "gone".into()]);
    assert_eq!(c, ["main", "wip", "feat/a", "develop", "release/1"]);
}

#[test]
fn picks_the_closest_base() {
    let main = vec!["main".to_string()];
    let cands: Vec<String> = ["main", "feat/a", "feat/b"].map(String::from).to_vec();
    let rel: HashMap<String, (u32, u32)> =
        [("main", (0, 2)), ("feat/a", (0, 1)), ("feat/b", (3, 2))]
            .map(|(k, v)| (k.to_string(), v))
            .into();
    let b = pick_base("x", None, &main, &cands, &rel);
    assert_eq!(
        (b.base.as_deref(), b.source, b.ahead, b.behind),
        (Some("feat/a"), BaseSource::Heuristic, 1, 0)
    );
    let r = pick_base("x", Some("feat/b"), &main, &cands, &rel);
    assert_eq!(
        (r.base.as_deref(), r.source, r.ahead, r.behind),
        (Some("feat/b"), BaseSource::Registry, 2, 3)
    );
    // feat/a contains x and has more on top: a descendant, not a base.
    let rel2: HashMap<String, (u32, u32)> = [("main", (0, 1)), ("feat/a", (2, 0))]
        .map(|(k, v)| (k.to_string(), v))
        .into();
    assert_eq!(
        pick_base("x", None, &main, &cands, &rel2).base.as_deref(),
        Some("main")
    );
    assert_eq!(
        pick_base("main", None, &main, &cands, &rel),
        BaseInfo::default()
    );
}
