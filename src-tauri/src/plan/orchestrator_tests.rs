use std::path::PathBuf;

use super::*;
use crate::config::defaults::default_config;
use crate::config::Project;
use crate::plan::instructions::{date_utc, render_instructions};

fn fake_build(
    a: &AgentProfile,
    v: &Vars,
    cwd: &Path,
) -> Result<CommandSpec, command::CommandError> {
    command::build_with(a, v, cwd, &|name: &str| {
        Some(PathBuf::from(format!("C:/bin/{name}.exe")))
    })
}

fn cfg(dir: &Path) -> AppConfig {
    let mut c = default_config();
    c.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: dir.to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
    });
    c
}

#[test]
fn renders_placeholders() {
    let c = default_config();
    let t = render_instructions(
        "{project_name} {today}\n{agents_table}",
        &c.agents[..1],
        "PG",
        "2026-12-16",
    );
    assert_eq!(
        t,
        "PG 2026-12-16\n- `claude-sonnet` — Claude Sonnet — levels: low, medium, high, xhigh, max \
         (default medium) — use for: Everyday features, fixes, tests, UI and docs."
    );
}

#[test]
fn utc_dates() {
    assert_eq!(date_utc(0), "1970-01-01");
    assert_eq!(date_utc(1_797_860_134_000), "2026-12-21");
    assert_eq!(date_utc(951_782_400_000), "2000-02-29");
}

#[test]
fn claude_gets_the_instructions_file_flag() {
    let dir = tempfile::tempdir().unwrap();
    let c = cfg(dir.path());
    let (spec, meta) = plan_orchestrator(&c, dir.path(), "p1", None, 0, &fake_build).unwrap();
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
    assert!(spec.args.contains(&"--session-id".to_string()));
    assert_eq!(meta.kind, SessionKind::Orchestrator);
    assert!(!meta.has_history && meta.conversation_id.is_some());
}

#[test]
fn antigravity_reads_the_file_from_its_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    c.orchestrator.agent_id = "gemini-neon".into();
    let (spec, meta) =
        plan_orchestrator(&c, dir.path(), "p1", Some("plan login"), 0, &fake_build).unwrap();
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
    assert!(plan_orchestrator(&c, dir.path(), "nope", None, 0, &fake_build).is_err());
    c.orchestrator.agent_id = "ghost".into();
    let e = plan_orchestrator(&c, dir.path(), "p1", None, 0, &fake_build).unwrap_err();
    assert_eq!(e, "Agent not found: ghost");
}
