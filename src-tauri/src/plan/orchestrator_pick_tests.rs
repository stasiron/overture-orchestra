use super::tests::{cfg, env, fake_build};
use super::*;
use crate::config::Provider;

fn pick<'a>(agent_id: &'a str, effort: Option<&'a str>) -> Pick<'a> {
    Pick {
        agent_id: Some(agent_id),
        effort,
    }
}

#[test]
fn chosen_agent_overrides_settings() {
    let dir = tempfile::tempdir().unwrap();
    let c = cfg(dir.path());
    let p = pick("gemini-neon", None);
    let (spec, meta) =
        plan_orchestrator(&c, &env(dir.path()), "p1", (Some("x"), p), 0, &fake_build).unwrap();
    assert!(spec.args.iter().any(|a| a == "--add-dir"));
    assert_eq!(meta.agent_id.as_deref(), Some("gemini-neon"));
}

#[test]
fn chosen_level_is_used_and_unknown_one_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    c.orchestrator.effort = Some("low".into());
    let id = c.orchestrator.agent_id.clone();
    let agent = c.agents.iter().find(|a| a.id == id).unwrap();
    let level = agent.efforts.last().unwrap().clone();
    let (a, e) = resolve_agent(&c, pick(&id, Some(&level))).unwrap();
    assert_eq!(e.as_deref(), Some(level.as_str()));
    let (_, e) = resolve_agent(&c, pick(&id, Some("nonsense"))).unwrap();
    assert_eq!(e, a.default_effort);
}

#[test]
fn chosen_agent_of_turned_off_provider_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    c.disabled_providers = vec![Provider::Antigravity];
    let p = pick("gemini-neon", None);
    let e = plan_orchestrator(&c, &env(dir.path()), "p1", (None, p), 0, &fake_build).unwrap_err();
    assert_eq!(e, "Agent gemini-neon is turned off in Settings");
}

#[test]
fn switched_off_model_or_level_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    let id = c.orchestrator.agent_id.clone();
    let i = c.agents.iter().position(|a| a.id == id).unwrap();
    let label = c.agents[i].label.clone();
    c.agents[i].disabled_efforts = vec!["high".into()];
    let start = |c: &AppConfig, p: Pick| {
        plan_orchestrator(c, &env(dir.path()), "p1", (None, p), 0, &fake_build)
    };
    let level_off = format!("Level \"high\" of {label} is turned off in Settings → Agents");
    assert_eq!(start(&c, pick(&id, Some("high"))).unwrap_err(), level_off);
    // The level saved in Settings → Orchestrator is refused the same way.
    c.orchestrator.effort = Some("high".into());
    assert_eq!(start(&c, Pick::default()).unwrap_err(), level_off);
    // Without a chosen level the default moves to an active one.
    c.orchestrator.effort = None;
    let (_, meta) = start(&c, Pick::default()).unwrap();
    assert_eq!(meta.effort, c.agents[i].active_default());
    assert_ne!(meta.effort.as_deref(), Some("high"));
    c.agents[i].enabled = false;
    assert_eq!(
        start(&c, Pick::default()).unwrap_err(),
        format!("Agent \"{label}\" is turned off in Settings → Agents")
    );
}

#[test]
fn instructions_leave_out_switched_off_models() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    let neon = c.agents.iter_mut().find(|a| a.id == "gemini-neon");
    neon.unwrap().enabled = false;
    let request = (None, Pick::default());
    plan_orchestrator(&c, &env(dir.path()), "p1", request, 0, &fake_build).unwrap();
    let text = std::fs::read_to_string(dir.path().join("orchestrator/p1.md")).unwrap();
    assert!(text.contains("- `gemini-carbon`") && !text.contains("- `gemini-neon`"));
}
