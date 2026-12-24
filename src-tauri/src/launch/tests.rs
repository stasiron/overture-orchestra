use std::sync::Arc;

use super::*;
use crate::config::defaults::default_config;
use crate::config::Provider;
use crate::config::{AppConfig, Project};
use crate::pty::OutputSink;
use crate::pty::{SessionKind, SessionManager};
use crate::usage::UsagePaths;

struct NoSink;
impl OutputSink for NoSink {
    fn output(&self, _: &str, _: &str) {}
    fn status(&self, _: &SessionInfo) {}
}

fn project(path: &str) -> Project {
    Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: path.into(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    }
}

/// Default config whose agents run `cmd` (always present), keeping their providers.
pub(super) fn cfg() -> AppConfig {
    let mut c = default_config();
    for a in &mut c.agents {
        a.command = "cmd".into();
    }
    c.projects
        .push(project(&std::env::temp_dir().to_string_lossy()));
    c
}

pub(super) fn req(
    agent: Option<&str>,
    conversation: ConversationMode,
    prompt: Option<&str>,
) -> StartRequest {
    StartRequest {
        project_id: "p1".into(),
        agent_id: agent.map(String::from),
        prompt: prompt.map(String::from),
        conversation,
        external: false,
        cols: 80,
        rows: 24,
        effort: None,
    }
}

#[test]
fn new_claude_conversation_gets_the_given_id() {
    let r = req(Some("claude-sonnet"), ConversationMode::New, Some("fix it"));
    let (spec, meta) = plan_start(&cfg(), &r, Some("u-1")).unwrap();
    assert!(spec
        .args
        .ends_with(&["fix it".into(), "--session-id".into(), "u-1".into()]));
    assert_eq!(meta.conversation_id.as_deref(), Some("u-1"));
    assert_eq!(meta.kind, SessionKind::Manual);
}

#[test]
fn resume_ignores_the_prompt() {
    let mode = ConversationMode::Resume { id: "c-9".into() };
    let (spec, meta) =
        plan_start(&cfg(), &req(Some("claude-opus"), mode, Some("x")), None).unwrap();
    assert!(spec
        .args
        .ends_with(&["high".into(), "--resume".into(), "c-9".into()]));
    assert_eq!(meta.conversation_id.as_deref(), Some("c-9"));
}

#[test]
fn antigravity_continue_has_no_known_id() {
    let (spec, meta) = plan_start(
        &cfg(),
        &req(Some("gemini-neon"), ConversationMode::Continue, None),
        None,
    )
    .unwrap();
    assert_eq!(spec.args.last().map(String::as_str), Some("--continue"));
    assert_eq!(meta.provider, Some(Provider::Antigravity));
    assert!(meta.conversation_id.is_none());
}

#[test]
fn shell_session_has_no_agent() {
    let (spec, meta) = plan_start(&cfg(), &req(None, ConversationMode::New, None), None).unwrap();
    assert_eq!(spec.args, ["-NoLogo"]);
    assert_eq!(meta.kind, SessionKind::Shell);
    assert_eq!(meta.title, SHELL_TITLE);
}

#[test]
fn unknown_project_agent_or_folder_are_errors() {
    let c = cfg();
    let mut r = req(None, ConversationMode::New, None);
    r.project_id = "nope".into();
    assert_eq!(
        plan_start(&c, &r, None).unwrap_err(),
        "Project not found: nope"
    );
    let r = req(Some("ghost"), ConversationMode::New, None);
    assert_eq!(
        plan_start(&c, &r, None).unwrap_err(),
        "Agent not found: ghost"
    );
    let mut c2 = cfg();
    c2.projects[0].path = "C:/definitely/not/here/2o".into();
    let e = plan_start(&c2, &req(None, ConversationMode::New, None), None).unwrap_err();
    assert!(e.starts_with("Project folder does not exist"));
}

#[test]
fn start_records_new_claude_conversations() {
    let dir = tempfile::tempdir().unwrap();
    let convs = ConversationStore::load(dir.path().join("c.json"));
    let m = SessionManager::new(Arc::new(NoSink));
    let mut r = req(
        Some("claude-sonnet"),
        ConversationMode::New,
        Some("add a login page"),
    );
    r.cols = 80;
    let usage = UsagePaths {
        settings: Some("C:/2o/claude-settings.json".into()),
        agy_settings: None,
        dir: dir.path().join("status"),
    };
    let info = start(&cfg(), &m, &convs, &usage, None, &r)
        .unwrap()
        .unwrap();
    let recent = convs.recent("p1");
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].title, "add a login page");
    assert_eq!(info.conversation_id.as_deref(), Some(recent[0].id.as_str()));
    m.kill_all();
}
