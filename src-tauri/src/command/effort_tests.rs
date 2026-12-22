use std::path::{Path, PathBuf};

use super::*;
use crate::config::defaults::default_agents;

fn agent(id: &str) -> AgentProfile {
    default_agents()
        .into_iter()
        .find(|a| a.id == id)
        .expect("default agent")
}

fn exe(name: &str) -> Option<PathBuf> {
    Some(PathBuf::from(format!(r"C:\bin\{name}.exe")))
}

fn vars(prompt: Option<&str>) -> Vars {
    Vars {
        prompt: prompt.map(String::from),
        ..Default::default()
    }
}

#[test]
fn effort_overrides_the_default_and_must_exist() {
    let mut v = vars(Some("say {effort}"));
    v.effort = Some("max".into());
    let s = build_with(&agent("claude-sonnet"), &v, Path::new("."), &exe).unwrap();
    assert_eq!(
        s.args,
        ["--model", "sonnet", "--effort", "max", "say {effort}"]
    );
    v.effort = Some("xhigh".into());
    let e = build_with(&agent("gemini-carbon"), &v, Path::new("."), &exe).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Agent gemini-carbon has no effort level \"xhigh\""
    );
}

#[test]
fn missing_model_or_effort_drops_the_flag() {
    let mut a = agent("claude-sonnet");
    a.model = None;
    a.default_effort = None;
    let s = build_with(&a, &vars(Some("go")), Path::new("."), &exe).unwrap();
    assert_eq!(s.args, ["go"]);
}

#[test]
fn switched_off_model_or_level_is_refused_and_the_default_moves() {
    let mut a = agent("claude-sonnet");
    a.disabled_efforts = vec!["medium".into()];
    let mut v = vars(Some("go"));
    let s = build_with(&a, &v, Path::new("."), &exe).unwrap();
    assert_eq!(s.args, ["--model", "sonnet", "--effort", "low", "go"]);
    v.effort = Some("medium".into());
    let e = build_with(&a, &v, Path::new("."), &exe).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Level \"medium\" of Claude Sonnet is turned off in Settings → Agents"
    );
    a.enabled = false;
    let e = build_with(&a, &vars(None), Path::new("."), &exe).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Agent \"Claude Sonnet\" is turned off in Settings → Agents"
    );
}
