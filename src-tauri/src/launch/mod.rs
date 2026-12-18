//! Sessions the user starts by hand: an agent (new or resumed conversation) or PowerShell,
//! inside 2O or in a real Windows Terminal window.

mod folder;
mod plan;

pub use folder::{plan_in_folder, start_in_folder, FolderStart};
pub use plan::{manual_meta, plan_start, StartRequest, SHELL_TITLE};

use crate::command::external::open_external;
use crate::command::CommandSpec;
use crate::command::{assigns_ids, ConversationMode};
use crate::config::{AppConfig, Provider};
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
    req: &StartRequest,
) -> Result<Option<SessionInfo>, String> {
    let (project, agent) = find(cfg, req)?;
    let new_id = agent
        .filter(|a| assigns_ids(&a.provider) && req.conversation == ConversationMode::New)
        .map(|_| uuid::Uuid::new_v4().to_string());
    let (mut spec, meta) = plan_start(cfg, req, new_id.as_deref())?;
    if !req.external {
        add_status_line(&mut spec, meta.provider.as_ref(), usage);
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

/// Claude and `agy` sessions in 2O report their state, context and tokens through
/// 2O's status line command (and Claude also through hooks).
pub fn add_status_line(spec: &mut CommandSpec, provider: Option<&Provider>, usage: &UsagePaths) {
    let settings = match provider {
        Some(Provider::Claude) => usage.settings.as_deref(),
        Some(Provider::Antigravity) => usage.agy_settings.as_deref(),
        _ => None,
    };
    if let Some(path) = settings {
        spec.args.push("--settings".into());
        spec.args.push(path.to_string_lossy().to_string());
    }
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
    let (conversation, keep_id) = reopen_mode(&info);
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
    let (spec, meta) = plan_start(cfg, &req, keep_id.as_deref())?;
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
