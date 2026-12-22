use super::*;
use crate::config::model::*;

fn agent(id: &str) -> AgentProfile {
    AgentProfile {
        id: id.into(),
        label: id.into(),
        provider: Provider::Claude,
        command: "claude".into(),
        args: vec!["{prompt}".into()],
        instructions_args: None,
        color: "#D97757".into(),
        ..Default::default()
    }
}

fn project(id: &str) -> Project {
    Project {
        id: id.into(),
        name: id.into(),
        path: "C:/p".into(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
    }
}

fn valid() -> AppConfig {
    AppConfig {
        version: 1,
        projects: vec![project("p1"), project("p2")],
        agents: vec![agent("claude-sonnet"), agent("gemini")],
        orchestrator: OrchestratorConfig {
            agent_id: "gemini".into(),
            effort: None,
            instructions_template: String::new(),
        },
        task_prompt_template: "{step}".into(),
        parallel_limits: ParallelLimits {
            claude: 3,
            antigravity: 3,
            codex: 3,
            custom: 3,
        },
        worktree_root: None,
        ui: UiConfig::default(),
        disabled_providers: vec![],
        local_model: Default::default(),
    }
}

fn single_error(cfg: &AppConfig, needle: &str) {
    let errs = validate(cfg);
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].contains(needle), "{errs:?}");
}

#[test]
fn valid_config_has_no_errors() {
    assert!(validate(&valid()).is_empty());
}

#[test]
fn duplicate_project_id() {
    let mut c = valid();
    c.projects[1].id = "p1".into();
    single_error(&c, "Duplicate project id: p1");
}

#[test]
fn duplicate_agent_id() {
    let mut c = valid();
    c.agents[0].id = "gemini".into();
    single_error(&c, "Duplicate agent id: gemini");
}

#[test]
fn bad_project_color() {
    let mut c = valid();
    c.projects[0].color = "red".into();
    single_error(&c, "invalid color: red");
}

#[test]
fn bad_agent_color() {
    let mut c = valid();
    c.agents[0].color = "#12345".into();
    single_error(&c, "invalid color: #12345");
}

#[test]
fn agent_id_not_kebab_case() {
    for bad in ["Claude", "claude_sonnet", "-a", "a--b", ""] {
        let mut c = valid();
        c.agents[0].id = bad.into();
        single_error(&c, "kebab-case");
    }
}

#[test]
fn orchestrator_agent_missing() {
    let mut c = valid();
    c.orchestrator.agent_id = "nope".into();
    single_error(&c, "Orchestrator agent does not exist: nope");
}

#[test]
fn parallel_limit_out_of_range() {
    for v in [0, 21] {
        let mut c = valid();
        c.parallel_limits.codex = v;
        single_error(&c, "Parallel limit for codex");
    }
}

#[test]
fn summaries_without_model_warn_but_stay_valid() {
    let mut c = valid();
    assert!(warnings(&c).is_empty());
    c.local_model.enabled = true;
    assert!(validate(&c).is_empty());
    let w = warnings(&c);
    assert!(w.len() == 1 && w[0].contains("no summary model"), "{w:?}");
    c.local_model.summary_model = "m:1b".into();
    assert!(warnings(&c).is_empty());
}

#[test]
fn missing_prompt_placeholder() {
    let mut c = valid();
    c.agents[1].args = vec!["-i".into()];
    single_error(&c, "args must contain {prompt}");
}

#[test]
fn effort_placeholders_need_values() {
    let mut c = valid();
    c.agents[1].args = vec!["--model".into(), "{model}".into(), "{prompt}".into()];
    single_error(&c, "uses {model} but has no model");
    c.agents[1].args = vec!["--effort".into(), "{effort}".into(), "{prompt}".into()];
    single_error(&c, "uses {effort} but has no levels");
    c.agents[1].efforts = vec!["low".into()];
    c.agents[1].default_effort = Some("high".into());
    single_error(&c, "default level \"high\" is not one of its levels");
    c.agents[1].default_effort = Some("low".into());
    c.orchestrator.effort = Some("max".into());
    single_error(&c, "Orchestrator effort \"max\" is not a level of gemini");
}
