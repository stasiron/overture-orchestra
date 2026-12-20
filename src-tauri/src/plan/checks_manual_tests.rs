use crate::config::defaults::default_agents;
use crate::plan::checks::check_plan;
use crate::plan::load::load_plan;
use crate::plan::model::{Plan, PlanFile};

const STEP: &str =
    r#"{"id":1,"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[],"files":["a"]}"#;

fn plan(status: &str, checks: &str) -> Plan {
    let text = format!(
        r#"{{"version":1,"title":"t","status":"{status}","targetBranch":"main","steps":[{STEP}],"checks":[{checks}]}}"#
    );
    let mut p = load_plan(&text, "", "login", "f");
    check_plan(&mut p, &default_agents());
    p
}

#[test]
fn valid_checks_are_loaded_without_problems() {
    let p = plan(
        "ready",
        r#"{"id":"a","text":"Click Run","expect":"It starts","group":"Stage 1"},{"id":"b","text":"Quit"}"#,
    );
    assert!(p.errors.is_empty() && p.warnings.is_empty(), "{:?}", p);
    assert_eq!(p.checks.len(), 2);
    assert_eq!(p.checks[0].group, "Stage 1");
    assert_eq!(p.checks[1].expect, "");
}

#[test]
fn empty_id_or_text_is_an_error() {
    let p = plan("draft", r#"{"id":" ","text":"x"},{"id":"b","text":""}"#);
    assert_eq!(
        p.errors,
        ["Check 1 has an empty id", "Check \"b\" has no text"]
    );
}

#[test]
fn repeated_id_is_an_error() {
    let p = plan("draft", r#"{"id":"a","text":"x"},{"id":"a","text":"y"}"#);
    assert_eq!(p.errors, ["Check \"a\" appears more than once"]);
}

#[test]
fn live_plan_without_checks_warns() {
    for status in ["ready", "in_progress"] {
        let p = plan(status, "");
        assert_eq!(p.warnings, ["No manual checks for the human"], "{status}");
    }
    assert!(plan("draft", "").warnings.is_empty());
    assert!(plan("done", "").warnings.is_empty());
}

#[test]
fn old_plan_without_checks_field_still_loads() {
    let text = format!(r#"{{"version":1,"title":"t","steps":[{STEP}]}}"#);
    let p = load_plan(&text, "", "login", "f");
    assert!(p.errors.is_empty() && p.checks.is_empty());
}

#[test]
fn unknown_check_field_is_rejected() {
    let text = format!(
        r#"{{"version":1,"title":"t","steps":[{STEP}],"checks":[{{"id":"a","text":"x","oops":1}}]}}"#
    );
    assert!(serde_json::from_str::<PlanFile>(&text).is_err());
}
