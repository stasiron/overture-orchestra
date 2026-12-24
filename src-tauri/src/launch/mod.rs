//! Sessions the user starts by hand: an agent (new or resumed conversation) or PowerShell,
//! inside 2O or in a real Windows Terminal window.

mod folder;
mod plan;
pub mod session_skills;
mod settings;

pub use folder::{plan_in_folder, start_in_folder, FolderStart};
pub use plan::{manual_meta, plan_start, StartRequest, SHELL_TITLE};
pub use settings::{add_agent_settings, add_external_settings, add_status_line};

use std::path::Path;

use crate::command::external::open_external;
use crate::command::{assigns_ids, ConversationMode};
use crate::config::AppConfig;
use crate::conversations::{title_for, ConversationStore, RecentConversation};
use crate::pty::{now_ms, SessionInfo, SessionManager};
use crate::usage::{store, UsagePaths};
use plan::find;

/// Starts the session; `None` when it went to Windows Terminal.
pub fn start(
    cfg: &AppConfig,
    sessions: &SessionManager,
    convs: &ConversationStore,
    usage: &UsagePaths,
    home: Option<&Path>,
    req: &StartRequest,
) -> Result<Option<SessionInfo>, String> {
    let (project, agent) = find(cfg, req)?;
    let new_id = agent
        .filter(|a| assigns_ids(&a.provider) && req.conversation == ConversationMode::New)
        .map(|_| uuid::Uuid::new_v4().to_string());
    let (mut spec, mut meta) = plan_start(cfg, req, new_id.as_deref())?;
    if let Some(a) = agent {
        let prompt = (req.conversation == ConversationMode::New)
            .then_some(req.prompt.as_deref())
            .flatten();
        meta.skills =
            session_skills::resolve_session(cfg, home, project, a, None, None, prompt).choice;
    }
    if req.external {
        add_external_settings(&mut spec, &meta, usage);
    } else {
        add_agent_settings(cfg, &mut spec, &mut meta, usage);
    }
    // Without a prompt the conversation is recorded at the first message (see TauriSink).
    if let (Some(id), Some(a), true) = (&new_id, agent, meta.has_history) {
        let title = title_for(req.prompt.as_deref(), &a.label);
        let recent = RecentConversation {
            id: id.clone(),
            project_id: project.id.clone(),
            agent_id: a.id.clone(),
            title,
            started_at_ms: now_ms(),
        };
        convs.add(recent)?;
    }
    if req.external {
        open_external(&spec, &format!("{} · {}", project.name, meta.title))?;
        return Ok(None);
    }
    sessions
        .start(spec, meta, req.cols, req.rows, None)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// How to open the session's conversation again, and the id a new one must keep.
/// A Claude conversation without messages does not exist yet: it starts anew under
/// the same id instead of failing with "No conversation found".
pub fn reopen_mode(info: &SessionInfo) -> (ConversationMode, Option<String>) {
    match (&info.agent_id, &info.conversation_id) {
        (None, _) => (ConversationMode::New, None),
        (Some(_), Some(id)) if info.has_history => {
            (ConversationMode::Resume { id: id.clone() }, None)
        }
        (Some(_), Some(id)) => (ConversationMode::New, Some(id.clone())),
        (Some(_), None) => (ConversationMode::Continue, None),
    }
}

/// Command and metadata for moving `info` to Windows Terminal, keeping its saved skills.
pub fn plan_pop_out(
    cfg: &AppConfig,
    info: &SessionInfo,
    usage: &UsagePaths,
) -> Result<(crate::command::CommandSpec, SessionInfo), String> {
    let (conversation, keep_id) = reopen_mode(info);
    let req = StartRequest {
        project_id: info.project_id.clone(),
        agent_id: info.agent_id.clone(),
        prompt: None,
        conversation,
        external: true,
        cols: 0,
        rows: 0,
        effort: info.effort.clone(),
    };
    let (mut spec, mut meta) = plan_start(cfg, &req, keep_id.as_deref())?;
    meta.skills = info.skills.clone();
    add_external_settings(&mut spec, &meta, usage);
    Ok((spec, meta))
}

/// Moves a session to Windows Terminal: the same conversation continues there
/// (Claude by id, Antigravity its latest), and the terminal in 2O is closed.
pub fn pop_out(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    id: &str,
) -> Result<(), String> {
    let mut info = sessions
        .list()
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| format!("Session not found: {id}"))?;
    if info.conversation_id.is_none() {
        // Continued or picked conversations: Claude's status line told us the id.
        info.conversation_id = store::read(&usage.dir, id).and_then(|r| r.conversation_id);
    }
    let (spec, meta) = plan_pop_out(cfg, &info, usage)?;
    // The agent must stop writing this conversation before it opens elsewhere.
    sessions.kill(id).map_err(|e| e.to_string())?;
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == info.project_id)
        .map_or("2O", |p| p.name.as_str());
    open_external(&spec, &format!("{project} · {}", meta.title))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod reopen_tests;

#[cfg(test)]
mod provider_tests;
