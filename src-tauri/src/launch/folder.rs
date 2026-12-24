//! A session started in another folder than the project's (e.g. a branch's worktree),
//! without a first message: a new or reopened agent conversation, or PowerShell.

use std::path::Path;

use super::add_agent_settings;
use super::plan::{plan_start, StartRequest};
use crate::command::{assigns_ids, CommandSpec, ConversationMode};
use crate::config::{AppConfig, SkillChoice};
use crate::pty::{SessionInfo, SessionManager};
use crate::usage::UsagePaths;

pub struct FolderStart<'a> {
    pub project_id: &'a str,
    /// None = PowerShell.
    pub agent_id: Option<&'a str>,
    pub cwd: &'a Path,
    pub branch: Option<&'a str>,
    pub title: String,
    pub conversation: ConversationMode,
    /// The id a new Claude conversation must keep (reopening one without messages).
    pub keep_id: Option<&'a str>,
    /// None = the agent's default effort.
    pub effort: Option<String>,
    /// Resolved non-default skills and plugin modes for this session.
    pub skills: SkillChoice,
    pub cols: u16,
    pub rows: u16,
}

/// What to run for a folder start (with 2O's status line) and how to describe it.
pub fn plan_in_folder(
    cfg: &AppConfig,
    usage: &UsagePaths,
    s: &FolderStart,
) -> Result<(CommandSpec, SessionInfo), String> {
    let req = StartRequest {
        project_id: s.project_id.into(),
        agent_id: s.agent_id.map(String::from),
        prompt: None,
        conversation: s.conversation.clone(),
        external: false,
        cols: s.cols,
        rows: s.rows,
        effort: s.effort.clone(),
    };
    let provider = s
        .agent_id
        .and_then(|id| cfg.agents.iter().find(|a| a.id == id))
        .map(|a| &a.provider);
    let new_id = match (s.keep_id, provider) {
        (Some(id), _) => Some(id.to_string()),
        (None, Some(p)) if assigns_ids(p) && s.conversation == ConversationMode::New => {
            Some(uuid::Uuid::new_v4().to_string())
        }
        _ => None,
    };
    let (mut spec, mut meta) = plan_start(cfg, &req, new_id.as_deref())?;
    spec.cwd = s.cwd.to_path_buf();
    meta.cwd = s.cwd.to_string_lossy().to_string();
    meta.branch = s.branch.map(String::from);
    meta.title = s.title.clone();
    meta.skills = s.skills.clone();
    add_agent_settings(cfg, &mut spec, &mut meta, usage);
    Ok((spec, meta))
}

pub fn start_in_folder(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    s: FolderStart,
) -> Result<SessionInfo, String> {
    let (spec, meta) = plan_in_folder(cfg, usage, &s)?;
    sessions
        .start(spec, meta, s.cols, s.rows, None)
        .map_err(|e| e.to_string())
}
