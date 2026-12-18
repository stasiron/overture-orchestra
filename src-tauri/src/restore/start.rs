//! Reopening a session from the journal: the same conversation, folder, branch and plan step.
//! Runs only when the human clicks Restore.

use std::path::Path;

use serde::Serialize;

use super::OpenSession;
use crate::command::CommandSpec;
use crate::config::AppConfig;
use crate::launch::{plan_in_folder, reopen_mode, FolderStart};
use crate::pty::{SessionInfo, SessionManager};
use crate::usage::UsagePaths;

/// Terminal size until the front fits the terminal to its pane.
const COLS: u16 = 120;
const ROWS: u16 = 30;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub title: String,
    pub ok: bool,
    /// Empty when restored; otherwise why the session was skipped.
    pub message: String,
}

/// Why the session cannot come back, or None when it can.
pub fn skip_reason(cfg: &AppConfig, s: &OpenSession) -> Option<String> {
    if !Path::new(&s.cwd).is_dir() {
        return Some(format!("Folder no longer exists: {}", s.cwd));
    }
    if !cfg.projects.iter().any(|p| p.id == s.project_id) {
        return Some("The project was removed from 2O".into());
    }
    let id = s.agent_id.as_deref()?;
    match cfg.agents.iter().find(|a| a.id == id) {
        None => Some(format!("Agent {id} was removed from Settings")),
        Some(a) if !cfg.provider_enabled(&a.provider) => {
            Some(format!("Agent {id} is turned off in Settings"))
        }
        Some(_) => None,
    }
}

/// What to run: the conversation reopened (Claude by id, a Claude conversation without
/// messages anew under the same id, otherwise the latest in the folder), with the entry's
/// folder, branch, effort and plan step. PowerShell comes back as a new terminal there.
pub fn plan_restore(
    cfg: &AppConfig,
    usage: &UsagePaths,
    s: &OpenSession,
) -> Result<(CommandSpec, SessionInfo), String> {
    if let Some(why) = skip_reason(cfg, s) {
        return Err(why);
    }
    let probe = SessionInfo {
        agent_id: s.agent_id.clone(),
        conversation_id: s.conversation_id.clone(),
        has_history: s.has_history,
        ..Default::default()
    };
    let (conversation, keep_id) = reopen_mode(&probe);
    let start = FolderStart {
        project_id: &s.project_id,
        agent_id: s.agent_id.as_deref(),
        cwd: Path::new(&s.cwd),
        branch: s.branch.as_deref(),
        title: s.title.clone(),
        conversation,
        keep_id: keep_id.as_deref(),
        effort: s.agent_id.as_ref().and(s.effort.clone()),
        cols: COLS,
        rows: ROWS,
    };
    let (spec, mut meta) = plan_in_folder(cfg, usage, &start)?;
    // The step card and the history see the same step as before.
    meta.kind = s.kind.clone();
    meta.plan_id = s.plan_id.clone();
    meta.step = s.step;
    Ok((spec, meta))
}

pub fn restore_one(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    s: &OpenSession,
) -> Result<SessionInfo, String> {
    let (spec, meta) = plan_restore(cfg, usage, s)?;
    // The human chose these sessions, so the parallel limit for new steps does not apply.
    sessions
        .start(spec, meta, COLS, ROWS, None)
        .map_err(|e| e.to_string())
}

/// Every chosen session, one result each; a skipped one never stops the rest.
pub fn restore_all(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    items: &[OpenSession],
) -> Vec<RestoreResult> {
    items
        .iter()
        .map(|s| {
            let done = restore_one(cfg, sessions, usage, s);
            RestoreResult {
                title: s.title.clone(),
                ok: done.is_ok(),
                message: done.err().unwrap_or_default(),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "start_tests.rs"]
mod start_tests;

#[cfg(test)]
#[path = "skip_tests.rs"]
mod skip_tests;
