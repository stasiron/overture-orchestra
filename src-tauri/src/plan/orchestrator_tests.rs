use std::path::PathBuf;

use super::*;
use crate::config::{defaults::default_config, Project};

pub(super) fn fake_build(
    a: &AgentProfile,
    v: &Vars,
    cwd: &Path,
) -> Result<CommandSpec, command::CommandError> {
    command::build_with(a, v, cwd, &|name: &str| {
        Some(PathBuf::from(format!("C:/bin/{name}.exe")))
    })
}

pub(super) fn env(dir: &Path) -> OrchestratorEnv<'_> {
    OrchestratorEnv {
        data_dir: dir,
        check_command: "CHECK",
        home: None,
    }
}

pub(super) fn cfg(dir: &Path) -> AppConfig {
    let mut c = default_config();
    c.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: dir.to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    c
}

#[test]
fn claude_gets_the_instructions_file_flag() {
    let dir = tempfile::tempdir().unwrap();
    let c = cfg(dir.path());
    let (spec, meta) = plan_orchestrator(
        &c,
        &env(dir.path()),
        "p1",
        (None, Pick::default()),
        0,
        &fake_build,
    )
    .unwrap();
    let file = dir.path().join("orchestrator").join("p1.md");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("Party Games")
            && text.contains("1970-01-01")
            && !text.contains("{agents_table}")
    );
    let i = spec
        .args
        .iter()
        .position(|a| a == "--append-system-prompt-file")
        .unwrap();
    assert_eq!(spec.args[i + 1], file.to_string_lossy());
    let add_dir = spec.args.iter().position(|a| a == "--add-dir").unwrap();
    assert_eq!(
        spec.args[add_dir + 1],
        dir.path().join("orchestrator").to_string_lossy()
    );
    let glossary = dir.path().join("orchestrator/glossary.md");
    assert!(
        glossary.is_file() && text.contains("glossary.md;") && !text.contains("Plany i kroki:")
    );
    assert!(spec.args.contains(&"--session-id".to_string()));
    assert_eq!(meta.kind, SessionKind::Orchestrator);
    assert!(!meta.has_history && meta.conversation_id.is_some());
}

#[test]
fn antigravity_reads_the_file_from_its_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    c.orchestrator.agent_id = "gemini-neon".into();
    let (spec, meta) = plan_orchestrator(
        &c,
        &env(dir.path()),
        "p1",
        (Some("plan login"), Pick::default()),
        0,
        &fake_build,
    )
    .unwrap();
    let prompt = spec
        .args
        .iter()
        .find(|a| a.starts_with("Przeczytaj"))
        .unwrap();
    assert!(prompt.ends_with(". plan login"), "{prompt}");
    let i = spec.args.iter().position(|a| a == "--add-dir").unwrap();
    assert_eq!(
        spec.args[i + 1],
        dir.path().join("orchestrator").to_string_lossy()
    );
    assert!(meta.has_history && meta.conversation_id.is_none());
}

#[test]
fn unknown_project_or_agent() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    assert!(plan_orchestrator(
        &c,
        &env(dir.path()),
        "nope",
        (None, Pick::default()),
        0,
        &fake_build
    )
    .is_err());
    c.orchestrator.agent_id = "ghost".into();
    let e = plan_orchestrator(
        &c,
        &env(dir.path()),
        "p1",
        (None, Pick::default()),
        0,
        &fake_build,
    )
    .unwrap_err();
    assert_eq!(e, "Agent not found: ghost");
}

#[test]
fn instructions_list_only_enabled_agents() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    c.disabled_providers = vec![crate::config::Provider::Antigravity];
    plan_orchestrator(
        &c,
        &env(dir.path()),
        "p1",
        (None, Pick::default()),
        0,
        &fake_build,
    )
    .unwrap();
    let text = std::fs::read_to_string(dir.path().join("orchestrator").join("p1.md")).unwrap();
    assert!(text.contains("claude-sonnet") && !text.contains("gemini-neon"));
}
