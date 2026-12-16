//! Starting sessions the user asked for by hand: an agent profile or PowerShell.

use std::path::{Path, PathBuf};

use crate::command::{self, resolve::resolve_program, CommandSpec, Vars};
use crate::config::{AgentProfile, AppConfig, Project};
use crate::pty::{SessionInfo, SessionKind, SessionManager, SessionStatus};

pub const SHELL_TITLE: &str = "PowerShell";

/// Session metadata before start; the manager fills id, status and times.
pub fn manual_meta(project: &Project, agent: Option<&AgentProfile>) -> SessionInfo {
    SessionInfo {
        id: String::new(),
        project_id: project.id.clone(),
        agent_id: agent.map(|a| a.id.clone()),
        provider: agent.map(|a| a.provider.clone()),
        kind: if agent.is_some() {
            SessionKind::Manual
        } else {
            SessionKind::Shell
        },
        plan_slug: None,
        step: None,
        cwd: project.path.clone(),
        branch: None,
        status: SessionStatus::Running,
        exit_code: None,
        started_at_ms: 0,
        title: agent.map_or(SHELL_TITLE.to_string(), |a| a.label.clone()),
    }
}

fn shell_spec(cwd: &Path) -> CommandSpec {
    CommandSpec {
        program: resolve_program("powershell").unwrap_or_else(|| PathBuf::from("powershell.exe")),
        args: vec!["-NoLogo".into()],
        cwd: cwd.to_path_buf(),
    }
}

/// Agent or PowerShell in the project's folder. Manual sessions have no task limit.
pub fn start_manual(
    cfg: &AppConfig,
    sessions: &SessionManager,
    project_id: &str,
    agent_id: Option<&str>,
    prompt: Option<String>,
    cols: u16,
    rows: u16,
) -> Result<SessionInfo, String> {
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| format!("Project not found: {project_id}"))?;
    let cwd = Path::new(&project.path);
    if !cwd.is_dir() {
        return Err(format!("Project folder does not exist: {}", project.path));
    }
    let agent = match agent_id {
        Some(id) => Some(
            cfg.agents
                .iter()
                .find(|a| a.id == id)
                .ok_or_else(|| format!("Agent not found: {id}"))?,
        ),
        None => None,
    };
    let spec = match agent {
        Some(a) => {
            command::build(a, &Vars { prompt, file: None }, cwd).map_err(|e| e.to_string())?
        }
        None => shell_spec(cwd),
    };
    sessions
        .start(spec, manual_meta(project, agent), cols, rows, None)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_config;
    use crate::pty::OutputSink;
    use std::sync::Arc;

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
        }
    }

    #[test]
    fn agent_session_is_manual_with_agent_label() {
        let cfg = default_config();
        let m = manual_meta(&project("C:/p"), Some(&cfg.agents[0]));
        assert_eq!(m.kind, SessionKind::Manual);
        assert_eq!(m.title, cfg.agents[0].label);
        assert_eq!(m.agent_id.as_deref(), Some("claude-sonnet"));
    }

    #[test]
    fn shell_session_has_no_agent() {
        let m = manual_meta(&project("C:/p"), None);
        assert_eq!(m.kind, SessionKind::Shell);
        assert_eq!(m.title, SHELL_TITLE);
        assert!(m.provider.is_none());
    }

    #[test]
    fn unknown_project_and_agent_are_errors() {
        let mut cfg = default_config();
        let dir = std::env::temp_dir().to_string_lossy().to_string();
        cfg.projects.push(project(&dir));
        let m = SessionManager::new(Arc::new(NoSink));
        let e = start_manual(&cfg, &m, "nope", None, None, 80, 24).unwrap_err();
        assert_eq!(e, "Project not found: nope");
        let e = start_manual(&cfg, &m, "p1", Some("ghost"), None, 80, 24).unwrap_err();
        assert_eq!(e, "Agent not found: ghost");
    }

    #[test]
    fn missing_project_folder_is_an_error() {
        let mut cfg = default_config();
        cfg.projects.push(project("C:/definitely/not/here/2o"));
        let m = SessionManager::new(Arc::new(NoSink));
        let e = start_manual(&cfg, &m, "p1", None, None, 80, 24).unwrap_err();
        assert!(e.starts_with("Project folder does not exist"));
    }
}
