use super::*;

fn fixture(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn slugs_and_ids() {
    assert_eq!(plan_slug("login.plan.json"), Some("login"));
    assert_eq!(plan_slug(".plan.json"), None);
    assert_eq!(plan_slug("TODO-login.md"), None);
    assert_eq!(plan_id("", "login"), "login");
    assert_eq!(plan_id("party-games", "login"), "party-games/login");
}

#[test]
fn reads_a_valid_plan() {
    let p = load_plan(
        &fixture("valid.plan.json"),
        "",
        "login",
        ".tasks/login.plan.json",
    );
    assert!(p.errors.is_empty(), "{:?}", p.errors);
    assert!(p.markers.is_empty());
    assert_eq!((p.title.as_str(), p.status.as_str()), ("Login", "ready"));
    assert_eq!(p.target_branch.as_deref(), Some("feat/login"));
    let s1 = p.step(1).unwrap();
    assert_eq!(
        (s1.agent_id.as_str(), s1.effort.as_deref()),
        ("claude-sonnet", Some("high"))
    );
    assert_eq!(s1.files, ["src/user.ts"]);
    let s2 = p.step(2).unwrap();
    assert_eq!(
        (s2.depends_on.clone(), s2.done, s2.effort.clone()),
        (vec![1], true, None)
    );
}

#[test]
fn broken_json_tells_where() {
    let p = load_plan(&fixture("broken.plan.json"), "", "broken", "f");
    assert!(p.steps.is_empty());
    assert_eq!(p.errors.len(), 1);
    assert!(
        p.errors[0].contains("expected `,` or `}` at line 4 column 3"),
        "{}",
        p.errors[0]
    );
}

#[test]
fn unknown_and_missing_fields_are_errors() {
    let typo = r#"{"version":1,"title":"t","steps":[{"id":1,"title":"a","task":"a","agent":"x","dependOn":[],"files":[]}]}"#;
    let e = &load_plan(typo, "", "t", "f").errors[0];
    assert!(e.contains("unknown field `dependOn`"), "{e}");
    let missing = r#"{"version":1,"title":"t","steps":[{"id":1,"title":"a","task":"a","agent":"x","files":[]}]}"#;
    let e = &load_plan(missing, "", "t", "f").errors[0];
    assert!(e.contains("missing field `dependsOn`"), "{e}");
}

#[test]
fn version_and_status_are_checked() {
    let p = load_plan(
        r#"{"version":2,"title":"t","status":"started","steps":[]}"#,
        "",
        "t",
        "f",
    );
    assert_eq!(
        p.errors,
        [
            "Unsupported plan version 2 (2O reads version 1)",
            "Unknown status \"started\" (use draft, ready, in_progress, done)"
        ]
    );
    let d = load_plan(r#"{"version":1,"title":"t","steps":[]}"#, "", "t", "f");
    assert_eq!(d.status, "draft");
}
