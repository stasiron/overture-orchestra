use super::*;
use crate::config::defaults::default_agents;
use crate::plan::load::load_plan;

fn plan(steps: &str) -> Plan {
    let text = format!(r#"{{"version":1,"title":"t","targetBranch":"main","steps":[{steps}]}}"#);
    let mut p = load_plan(&text, "", "overlap", "f");
    check_plan(&mut p, &default_agents());
    p
}

fn step(id: u32, deps: &str, files: &str) -> String {
    format!(
        r#"{{"id":{id},"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[{deps}],"files":[{files}]}}"#
    )
}

#[test]
fn paths_overlap_matches_equal_and_parent_folders() {
    assert!(paths_overlap("src/a", "src/a"));
    assert!(paths_overlap("src/a/", "src/a"));
    assert!(paths_overlap(
        "src/lib/components",
        "src/lib/components/Foo.svelte"
    ));
    assert!(paths_overlap(
        "src/lib/components/Foo.svelte",
        "src/lib/components"
    ));
    assert!(paths_overlap(
        r"src\lib\components\",
        "src/lib/components/nested/Foo.svelte"
    ));
    assert!(!paths_overlap("src/a", "src/ab"));
    assert!(!paths_overlap("src/ab", "src/a"));
    assert!(!paths_overlap("", "src/a"));
    assert!(!paths_overlap("/", "src/a"));
}

#[test]
fn parallel_folder_and_child_file_warns() {
    let p = plan(
        &[
            step(1, "", r#""src/lib/components""#),
            step(2, "", r#""src/lib/components/Foo.svelte""#),
            step(3, "1", r#""src/lib/components/Bar.svelte""#),
        ]
        .join(","),
    );
    assert!(p.errors.is_empty(), "{:?}", p.errors);
    assert_eq!(
        p.warnings,
        ["Steps 1 and 2 can run at the same time but both change src/lib/components"]
    );
    let rev = plan(
        &[
            step(1, "", r#""src/lib/components/Foo.svelte""#),
            step(2, "", r#""src/lib/components""#),
        ]
        .join(","),
    );
    assert_eq!(
        rev.warnings,
        ["Steps 1 and 2 can run at the same time but both change src/lib/components/Foo.svelte"]
    );
}

#[test]
fn sibling_prefixes_and_backslashes_are_checked_by_segment() {
    let p = plan(
        &[
            step(1, "", r#""src/a""#),
            step(2, "", r#""src/ab""#),
            step(3, "", r#""src\\a\\""#),
        ]
        .join(","),
    );
    assert!(p.errors.is_empty(), "{:?}", p.errors);
    assert_eq!(
        p.warnings,
        ["Steps 1 and 3 can run at the same time but both change src/a"]
    );
}
