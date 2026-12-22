use super::*;
use crate::config::defaults::{default_agents, default_config};
use crate::plan::load::load_plan;

/// A plan with target branch whose steps are given as JSON objects.
fn plan(steps: &str) -> Plan {
    let text = format!(r#"{{"version":1,"title":"t","targetBranch":"main","steps":[{steps}]}}"#);
    let mut p = load_plan(&text, "", "login", "f");
    check_plan(&mut p, &default_agents());
    p
}

fn step(id: u32, deps: &str, files: &str) -> String {
    format!(
        r#"{{"id":{id},"title":"s","task":"t","agent":"claude-sonnet","dependsOn":[{deps}],"files":[{files}]}}"#
    )
}

#[test]
fn only_unfinished_steps_report_a_switched_off_model_or_level() {
    let mut c = default_config();
    let sonnet = c.agents.iter_mut().find(|a| a.id == "claude-sonnet");
    sonnet.unwrap().disabled_efforts = vec!["max".into()];
    let opus = c.agents.iter_mut().find(|a| a.id == "claude-opus");
    opus.unwrap().enabled = false;
    let mut p = plan(&[step(1, "", r#""a""#), step(2, "1", r#""a""#)].join(","));
    p.steps[0].effort = Some("max".into());
    p.steps[1].agent_id = "claude-opus".into();
    let (mut finished, mut in_branch) = (p.clone(), p.clone());
    check_switches(&mut p, &c);
    assert_eq!(
        p.errors,
        [
            "Step 1: Level \"max\" of Claude Sonnet is turned off in Settings → Agents",
            "Step 2: Agent \"Claude Opus\" is turned off in Settings → Agents",
        ]
    );
    for i in 0..2 {
        finished.steps[i].done = true;
        in_branch.steps[i].done_in_branch = true;
    }
    for mut old in [finished, in_branch] {
        check_switches(&mut old, &c);
        assert!(old.errors.is_empty(), "{:?}", old.errors);
    }
}

#[test]
fn clean_tree_has_no_problems() {
    let p = plan(
        &[
            step(1, "", r#""a""#),
            step(2, "1", r#""a""#),
            step(3, "1", r#""b""#),
        ]
        .join(","),
    );
    assert!(
        p.errors.is_empty() && p.warnings.is_empty(),
        "{:?} {:?}",
        p.errors,
        p.warnings
    );
}

#[test]
fn step_errors_are_reported() {
    let bad = r#"{"id":2,"title":"s","task":"t","agent":"ghost","dependsOn":[2,7],"files":["x"]}"#;
    let lvl = r#"{"id":3,"title":"s","task":"t","agent":"gemini-carbon","effort":"max","dependsOn":[],"files":["y"]}"#;
    let p = plan(
        &[
            step(1, "", r#""a""#),
            step(1, "", r#""b""#),
            bad.into(),
            lvl.into(),
        ]
        .join(","),
    );
    assert_eq!(
        p.errors,
        [
            "Step 1 appears more than once",
            "Step 2 depends on itself",
            "Step 2 depends on missing step 7",
            "Step 2: unknown agent \"ghost\"",
            "Step 3: agent gemini-carbon has no level \"max\"",
        ]
    );
}

#[test]
fn cycles_are_errors() {
    let p = plan(
        &[
            step(1, "3", r#""a""#),
            step(2, "1", r#""b""#),
            step(3, "2", r#""c""#),
        ]
        .join(","),
    );
    assert_eq!(p.errors, ["Steps wait for each other in a cycle"]);
}

#[test]
fn parallel_steps_on_one_file_and_missing_parts_are_warnings() {
    let p = plan(
        &[
            step(1, "", r#""a","b""#),
            step(2, "", r#""b""#),
            step(3, "2", r#""b""#),
            step(4, "", ""),
        ]
        .join(","),
    );
    assert!(p.errors.is_empty(), "{:?}", p.errors);
    assert_eq!(
        p.warnings,
        [
            "Step 4 lists no files",
            "Steps 1 and 2 can run at the same time but both change b",
            "Steps 1 and 3 can run at the same time but both change b",
        ]
    );
    let mut q = load_plan(
        r#"{"version":1,"title":"t","steps":[]}"#,
        "",
        "Bad_Slug",
        "f",
    );
    check_plan(&mut q, &default_agents());
    assert_eq!(q.errors.len(), 1);
    assert_eq!(
        q.warnings,
        ["The plan has no targetBranch; steps start from the current branch"]
    );
}

#[test]
fn step_with_turned_off_provider_is_an_error() {
    let mut p = plan(&[step(1, "", r#""a""#)].join(","));
    let mut c = default_config();
    check_switches(&mut p, &c);
    assert!(p.errors.is_empty());
    c.disabled_providers = vec![crate::config::Provider::Claude];
    check_switches(&mut p, &c);
    assert_eq!(
        p.errors,
        ["Step 1: Agent claude-sonnet is turned off in Settings"]
    );
}
