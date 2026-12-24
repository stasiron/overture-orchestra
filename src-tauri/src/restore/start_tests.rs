use super::*;
use crate::config::defaults::default_config;
use crate::config::{Project, Provider};
use crate::pty::SessionKind;

/// Default agents running `cmd` (always present); the project lives in the temp folder.
pub(super) fn cfg() -> AppConfig {
    let mut c = default_config();
    for a in &mut c.agents {
        a.command = "cmd".into();
    }
    c.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: std::env::temp_dir().to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    c
}

pub(super) fn usage() -> UsagePaths {
    UsagePaths {
        settings: Some("C:/2o/s.json".into()),
        agy_settings: Some("C:/2o/a.json".into()),
        dir: "C:/2o/status".into(),
    }
}

/// Step 3 of a plan, worked on by Claude Opus in its worktree (`cwd`).
pub(super) fn step(cwd: &Path) -> OpenSession {
    OpenSession {
        session_id: "s1".into(),
        project_id: "p1".into(),
        agent_id: Some("claude-opus".into()),
        provider: Some(Provider::Claude),
        kind: SessionKind::Task,
        plan_id: Some("stage-5".into()),
        step: Some(3),
        cwd: cwd.to_string_lossy().to_string(),
        branch: Some("2o/stage-5/step-3".into()),
        title: "Step 3".into(),
        conversation_id: Some("c-1".into()),
        has_history: true,
        effort: Some("max".into()),
        skills: Default::default(),
        closed_at_ms: 1,
    }
}

pub(super) fn tail(spec: &CommandSpec, n: usize) -> Vec<&str> {
    let args: Vec<&str> = spec.args.iter().map(String::as_str).collect();
    args[args.len() - n..].to_vec()
}

#[test]
fn claude_resumes_by_id_in_the_same_folder_and_step() {
    let dir = tempfile::tempdir().unwrap();
    let (spec, meta) = plan_restore(&cfg(), &usage(), &step(dir.path())).unwrap();
    assert_eq!(spec.cwd, dir.path());
    assert!(spec.args.windows(2).any(|w| w == ["--effort", "max"]));
    assert_eq!(
        tail(&spec, 4),
        ["--resume", "c-1", "--settings", "C:/2o/s.json"]
    );
    assert_eq!(meta.kind, SessionKind::Task);
    assert_eq!(
        (meta.plan_id.as_deref(), meta.step),
        (Some("stage-5"), Some(3))
    );
    assert_eq!(meta.branch.as_deref(), Some("2o/stage-5/step-3"));
    assert_eq!(meta.cwd, dir.path().to_string_lossy());
    assert_eq!(meta.conversation_id.as_deref(), Some("c-1"));
    assert_eq!((meta.title.as_str(), meta.has_history), ("Step 3", true));
}

#[test]
fn claude_without_messages_starts_anew_under_the_same_id() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = step(dir.path());
    s.has_history = false;
    let (spec, meta) = plan_restore(&cfg(), &usage(), &s).unwrap();
    assert_eq!(
        tail(&spec, 4),
        ["--session-id", "c-1", "--settings", "C:/2o/s.json"]
    );
    assert!(!spec.args.iter().any(|a| a == "--resume"));
    assert_eq!(meta.conversation_id.as_deref(), Some("c-1"));
    assert!(!meta.has_history);
}

#[test]
fn antigravity_continues_the_latest_conversation_in_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = step(dir.path());
    s.agent_id = Some("gemini-neon".into());
    s.provider = Some(Provider::Antigravity);
    s.conversation_id = None;
    s.effort = Some("high".into());
    let (spec, meta) = plan_restore(&cfg(), &usage(), &s).unwrap();
    assert_eq!(spec.cwd, dir.path());
    assert_eq!(tail(&spec, 3), ["--continue", "--settings", "C:/2o/a.json"]);
    assert!(spec.args.iter().any(|a| a == "gemini-4-neon-high"));
    assert_eq!(meta.provider, Some(Provider::Antigravity));
    assert_eq!(meta.step, Some(3));
}

#[test]
fn powershell_comes_back_as_a_new_terminal_in_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = step(dir.path());
    (s.agent_id, s.provider, s.kind) = (None, None, SessionKind::Shell);
    (s.plan_id, s.step, s.title) = (None, None, "PowerShell".into());
    let (spec, meta) = plan_restore(&cfg(), &usage(), &s).unwrap();
    assert_eq!(
        (spec.args.as_slice(), spec.cwd.as_path()),
        (&["-NoLogo".to_string()][..], dir.path())
    );
    assert_eq!((meta.kind, meta.agent_id), (SessionKind::Shell, None));
}

#[test]
fn claude_restore_uses_saved_skills_in_per_session_settings() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let shared = d.join("claude-settings.json");
    let base =
        crate::usage::cli::settings_json(Path::new("C:/2o.exe"), &d.join("status"), &d.join("sig"));
    std::fs::write(&shared, base).unwrap();
    let usage = UsagePaths {
        settings: Some(shared),
        agy_settings: None,
        dir: d.join("status"),
    };
    let mut s = step(d);
    s.skills =
        serde_json::from_str(r#"{"states":{"ua@x":"on"},"modes":{"ponytail@ponytail":"lite"}}"#)
            .unwrap();
    let (spec, meta) = plan_restore(&cfg(), &usage, &s).unwrap();
    assert_eq!(meta.skills, s.skills);
    let i = spec.args.iter().position(|a| a == "--settings").unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&spec.args[i + 1]).unwrap()).unwrap();
    assert!(v["enabledPlugins"]["ua@x"] == true && v["env"]["PONYTAIL_DEFAULT_MODE"] == "lite");
    assert!(v.get("statusLine").is_some() && v.get("hooks").is_some());
}
