use super::defaults::default_config;
use super::local_coder::{sync_local_coder, LOCAL_CODER_ID};
use super::model::{AgentProfile, AppConfig};
use super::validate::{validate, warnings};

fn leveled(default: &str, off: &[&str]) -> AgentProfile {
    let list = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
    AgentProfile {
        efforts: list(&["low", "medium", "high", "max"]),
        default_effort: Some(default.into()),
        disabled_efforts: list(off),
        ..Default::default()
    }
}

fn orchestrator(c: &mut AppConfig) -> &mut AgentProfile {
    let id = c.orchestrator.agent_id.clone();
    c.agents.iter_mut().find(|a| a.id == id).unwrap()
}

#[test]
fn new_profile_is_on() {
    let a = AgentProfile::default();
    assert!(a.enabled);
    assert!(a.disabled_efforts.is_empty());
}

#[test]
fn old_config_loads_unchanged() {
    let current = default_config();
    let mut v = serde_json::to_value(&current).unwrap();
    for a in v["agents"].as_array_mut().unwrap() {
        let a = a.as_object_mut().unwrap();
        assert!(a.remove("enabled").is_some());
        assert!(a.remove("disabledEfforts").is_some());
    }
    let loaded: AppConfig = serde_json::from_value(v).unwrap();
    assert_eq!(loaded, current);
}

#[test]
fn active_efforts_skip_switched_off_and_unknown_levels() {
    let a = leveled("high", &["medium", "nope"]);
    assert_eq!(a.active_efforts(), ["low", "high", "max"]);
}

#[test]
fn active_default_prefers_lower_then_higher() {
    let pick = |off: &[&str]| leveled("high", off).active_default();
    assert_eq!(pick(&[]).as_deref(), Some("high"));
    assert_eq!(pick(&["high"]).as_deref(), Some("medium"));
    assert_eq!(pick(&["high", "medium"]).as_deref(), Some("low"));
    assert_eq!(pick(&["high", "medium", "low"]).as_deref(), Some("max"));
    assert_eq!(pick(&["low", "medium", "high", "max"]), None);
    assert_eq!(AgentProfile::default().active_default(), None);
}

#[test]
fn switched_off_agent_is_not_enabled() {
    let mut c = default_config();
    c.agents[0].enabled = false;
    let id = c.agents[0].id.clone();
    assert!(c.enabled_agents().all(|a| a.id != id));
}

#[test]
fn one_agent_must_stay_on() {
    let mut c = default_config();
    c.agents.iter_mut().for_each(|a| a.enabled = false);
    let errors = validate(&c);
    assert!(errors.contains(&"At least one agent must stay turned on".to_string()));
}

#[test]
fn one_level_must_stay_on() {
    let mut c = default_config();
    let a = &mut c.agents[0];
    a.disabled_efforts = a.efforts.clone();
    let errors = validate(&c);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("at least one level"));
}

#[test]
fn orchestrator_on_switched_off_model_or_level_warns() {
    let mut c = default_config();
    let a = orchestrator(&mut c);
    let (label, level) = (a.label.clone(), a.efforts[0].clone());
    a.enabled = false;
    a.disabled_efforts = vec![level.clone()];
    c.orchestrator.effort = Some(level.clone());
    assert!(validate(&c).is_empty());
    assert_eq!(
        warnings(&c),
        [
            format!("Agent \"{label}\" is turned off in Settings → Agents"),
            format!("Level \"{level}\" of {label} is turned off in Settings → Agents"),
        ]
    );
}

#[test]
fn local_coder_sync_keeps_the_switch() {
    let mut c = default_config();
    c.local_model.code_model = "qwen:7b".into();
    let downloaded = ["qwen:7b".to_string()];
    assert!(sync_local_coder(&mut c, &downloaded));
    let coder = c.agents.iter_mut().find(|a| a.id == LOCAL_CODER_ID);
    coder.unwrap().enabled = false;
    assert!(!sync_local_coder(&mut c, &downloaded));
}
