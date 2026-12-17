//! An agent session started by hand in another folder than the project's (e.g. a branch's worktree),
//! without a first message.

use std::path::Path;

use super::add_status_line;
use super::plan::{find, plan_start, StartRequest};
use crate::command::{assigns_ids, ConversationMode};
use crate::config::AppConfig;
use crate::pty::{SessionInfo, SessionManager};
use crate::usage::UsagePaths;

pub struct FolderStart<'a> {
    pub project_id: &'a str,
    pub agent_id: &'a str,
    pub cwd: &'a Path,
    pub branch: &'a str,
    pub title: String,
    pub cols: u16,
    pub rows: u16,
}

pub fn start_in_folder(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    s: FolderStart,
) -> Result<SessionInfo, String> {
    let req = StartRequest {
        project_id: s.project_id.into(),
        agent_id: Some(s.agent_id.into()),
        prompt: None,
        conversation: ConversationMode::New,
        external: false,
        cols: s.cols,
        rows: s.rows,
        effort: None,
    };
    let (_, agent) = find(cfg, &req)?;
    let new_id = agent
        .filter(|a| assigns_ids(&a.provider))
        .map(|_| uuid::Uuid::new_v4().to_string());
    let (mut spec, mut meta) = plan_start(cfg, &req, new_id.as_deref())?;
    spec.cwd = s.cwd.to_path_buf();
    meta.cwd = s.cwd.to_string_lossy().to_string();
    meta.branch = Some(s.branch.into());
    meta.title = s.title;
    add_status_line(&mut spec, meta.provider.as_ref(), usage.settings.as_deref());
    sessions
        .start(spec, meta, s.cols, s.rows, None)
        .map_err(|e| e.to_string())
}
