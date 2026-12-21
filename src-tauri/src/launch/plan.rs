//! What to run for a start request: program, arguments and session metadata.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::command::resolve::resolve_program;
use crate::command::{self, conversation_args, CommandSpec, ConversationMode, Vars};
use crate::config::{AgentProfile, AppConfig, Project};
use crate::pty::{SessionInfo, SessionKind, SessionStatus};

pub const SHELL_TITLE: &str = "PowerShell";

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StartRequest {
    pub project_id: String,
    /// None = PowerShell.
    pub agent_id: Option<String>,
    pub prompt: Option<String>,
    pub conversation: ConversationMode,
    /// true = Windows Terminal instead of a terminal inside 2O.
    pub external: bool,
    pub cols: u16,
    pub rows: u16,
    /// None = the agent's default effort.
    #[serde(default)]
    pub effort: Option<String>,
}

/// Session metadata before start; the manager fills id, status and times (an id set
/// here is kept: `add_agent_settings` names a session after its own settings file).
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
        plan_id: None,
        step: None,
        cwd: project.path.clone(),
        branch: None,
        effort: agent.and_then(|a| a.default_effort.clone()),
        conversation_id: None,
        has_history: false,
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

pub(super) fn find<'a>(
    cfg: &'a AppConfig,
    req: &StartRequest,
) -> Result<(&'a Project, Option<&'a AgentProfile>), String> {
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == req.project_id)
        .ok_or_else(|| format!("Project not found: {}", req.project_id))?;
    if !Path::new(&project.path).is_dir() {
        return Err(format!("Project folder does not exist: {}", project.path));
    }
    let agent = match &req.agent_id {
        Some(id) => Some(
            cfg.agents
                .iter()
                .find(|a| &a.id == id)
                .ok_or_else(|| format!("Agent not found: {id}"))
                .and_then(|a| {
                    if cfg.provider_enabled(&a.provider) {
                        Ok(a)
                    } else {
                        Err(format!("Agent {id} is turned off in Settings"))
                    }
                })?,
        ),
        None => None,
    };
    Ok((project, agent))
}

fn prompt_given(req: &StartRequest) -> bool {
    req.prompt
        .as_deref()
        .is_some_and(|p| !command::sanitize_prompt(p).is_empty())
}

/// What to run and how to describe it. `new_id` names a new Claude conversation.
pub fn plan_start(
    cfg: &AppConfig,
    req: &StartRequest,
    new_id: Option<&str>,
) -> Result<(CommandSpec, SessionInfo), String> {
    let (project, agent) = find(cfg, req)?;
    let cwd = Path::new(&project.path);
    let mut meta = manual_meta(project, agent);
    let Some(agent) = agent else {
        return Ok((shell_spec(cwd), meta));
    };
    let is_new = req.conversation == ConversationMode::New;
    let prompt = if is_new { req.prompt.clone() } else { None };
    let mut spec = command::build(
        agent,
        &Vars {
            prompt,
            file: None,
            effort: req.effort.clone(),
        },
        cwd,
    )
    .map_err(|e| e.to_string())?;
    spec.args.extend(conversation_args(
        &agent.provider,
        &req.conversation,
        new_id,
    ));
    meta.conversation_id = match &req.conversation {
        ConversationMode::New => new_id.map(String::from),
        ConversationMode::Resume { id } => Some(id.clone()),
        _ => None,
    };
    // A prompt is the first message; resumed conversations already have messages.
    meta.has_history = !is_new || prompt_given(req);
    if req.effort.is_some() {
        meta.effort = req.effort.clone();
    }
    Ok((spec, meta))
}
