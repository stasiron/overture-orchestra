use super::*;
use crate::config::defaults::default_agents;
use crate::plan::checks::check_plan;
use crate::plan::load::load_plan;
use crate::plan::model::PlanFile;

const STEP1: &str =
    r#"{"id":1,"title":"s1","task":"t","agent":"claude-sonnet","dependsOn":[],"files":["a"]}"#;
const STEP2: &str =
    r#"{"id":2,"title":"s2","task":"t","agent":"claude-sonnet","dependsOn":[1],"files":["b"]}"#;

fn plan_with(steps: &str, markers: &str) -> Plan {
    let text = format!(
        r#"{{"version":1,"title":"t","status":"ready","targetBranch":"main","steps":[{steps}],"checks":[{{"id":"c1","text":"ok"}}],"markers":[{markers}]}}"#
    );
    let mut p = load_plan(&text, "", "login", "f");
    check_plan(&mut p, &default_agents());
    p
}

#[test]
fn valid_markers_load_and_default_color_is_yellow() {
    let steps = format!("{STEP1},{STEP2}");
    let markers =
        r#"{"afterWave":1,"text":"STOP 1","color":"red"},{"afterWave":2,"text":"STOP 2"}"#;
    let p = plan_with(&steps, markers);
    assert!(p.errors.is_empty() && p.warnings.is_empty(), "{:?}", p);
    assert_eq!(p.markers.len(), 2);
    assert_eq!(
        p.markers[0],
        PlanMarker {
            after_wave: 1,
            text: "STOP 1".into(),
            color: "red".into()
        }
    );
    assert_eq!(p.markers[1].color, "yellow");
}

#[test]
fn old_plan_without_markers_field_still_loads() {
    let text = format!(r#"{{"version":1,"title":"t","steps":[{STEP1}]}}"#);
    let p = load_plan(&text, "", "login", "f");
    assert!(p.errors.is_empty() && p.markers.is_empty());
}

#[test]
fn unknown_marker_field_is_rejected() {
    let text = format!(
        r#"{{"version":1,"title":"t","steps":[{STEP1}],"markers":[{{"afterWave":1,"text":"x","oops":1}}]}}"#
    );
    assert!(serde_json::from_str::<PlanFile>(&text).is_err());
}

#[test]
fn empty_text_and_unknown_color_are_errors() {
    let p = plan_with(
        STEP1,
        r#"{"afterWave":1,"text":"  ","color":"red"},{"afterWave":1,"text":"ok","color":"orange"}"#,
    );
    assert_eq!(
        p.errors,
        [
            "Marker 1 has no text",
            "Marker 2 has unknown color \"orange\" (use red, yellow, green, blue, purple)"
        ]
    );
}

#[test]
fn after_wave_zero_or_past_last_wave_is_an_error() {
    let p = plan_with(
        STEP1,
        r#"{"afterWave":0,"text":"a"},{"afterWave":2,"text":"b"}"#,
    );
    assert_eq!(
        p.errors,
        [
            "Marker 1: afterWave must be at least 1",
            "Marker 2: afterWave 2 exceeds the number of waves (1)"
        ]
    );
}

#[test]
fn empty_plan_rejects_marker_after_wave_one() {
    let p = plan_with("", r#"{"afterWave":1,"text":"a"}"#);
    assert_eq!(
        p.errors,
        ["Marker 1: afterWave 1 exceeds the number of waves (0)"]
    );
}

#[test]
fn cycle_skips_wave_count_check_but_still_checks_other_rules() {
    let cycle = r#"{"id":1,"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[2],"files":["a"]},{"id":2,"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[1],"files":["b"]}"#;
    let p = plan_with(
        cycle,
        r#"{"afterWave":5,"text":"ok"},{"afterWave":0,"text":"","color":"pink"}"#,
    );
    assert_eq!(
        p.errors,
        [
            "Steps wait for each other in a cycle",
            "Marker 2 has no text",
            "Marker 2 has unknown color \"pink\" (use red, yellow, green, blue, purple)",
            "Marker 2: afterWave must be at least 1"
        ]
    );
}

#[test]
fn wave_count_ignores_missing_and_self_dependencies() {
    let steps = r#"{"id":1,"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[1,99],"files":["a"]},{"id":2,"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[1],"files":["b"]}"#;
    let p = load_plan(
        &format!(r#"{{"version":1,"title":"t","steps":[{steps}]}}"#),
        "",
        "login",
        "f",
    );
    assert_eq!(wave_count(&p), 2);
}
