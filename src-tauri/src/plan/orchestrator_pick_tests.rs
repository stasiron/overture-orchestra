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
