//! Reopening the terminals that were open when 2O last closed (Quit, restart, crash).
//! Nothing starts by itself: the human chooses what to restore.

pub mod journal;
pub mod start;

use std::path::Path;
use std::sync::Mutex;

pub use journal::{Journal, FILE};
pub use start::{restore_all, restore_one, RestoreResult};

use serde::{Deserialize, Serialize};

use crate::config::{Provider, SkillChoice};
use crate::pty::{SessionInfo, SessionKind, SessionStatus};

/// One terminal that was open when 2O closed.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OpenSession {
    /// The 2O session id in the run that wrote the entry (key of the entry and of the UI list).
    pub session_id: String,
    pub project_id: String,
    pub agent_id: Option<String>,
    pub provider: Option<Provider>,
    pub kind: SessionKind,
    pub plan_id: Option<String>,
    pub step: Option<u32>,
    pub cwd: String,
    pub branch: Option<String>,
    pub title: String,
    /// Claude: the conversation id (from the session or its status line); None = the latest in the folder.
    pub conversation_id: Option<String>,
    pub has_history: bool,
    pub effort: Option<String>,
    #[serde(default)]
    pub skills: SkillChoice,
    /// When 2O last saw the session open (Quit sets it to the moment of quitting).
    pub closed_at_ms: u64,
}

impl OpenSession {
    pub fn from_info(info: &SessionInfo, now_ms: u64) -> Self {
        Self {
            session_id: info.id.clone(),
            project_id: info.project_id.clone(),
            agent_id: info.agent_id.clone(),
            provider: info.provider.clone(),
            kind: info.kind.clone(),
            plan_id: info.plan_id.clone(),
            step: info.step,
            cwd: info.cwd.clone(),
            branch: info.branch.clone(),
            title: info.title.clone(),
            conversation_id: info.conversation_id.clone(),
            has_history: info.has_history,
            effort: info.effort.clone(),
            skills: info.skills.clone(),
            closed_at_ms: now_ms,
        }
    }
}

/// Sessions of the last run, taken from the journal at start, until restored or dismissed.
#[derive(Default)]
pub struct Pending(Mutex<Vec<OpenSession>>);

impl Pending {
    pub fn new(items: Vec<OpenSession>) -> Self {
        Self(Mutex::new(items))
    }

    pub fn list(&self) -> Vec<OpenSession> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Removes and returns every pending session (restored or dismissed).
    pub fn clear(&self) -> Vec<OpenSession> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// A live Claude session started without a known id (continued or picked conversation)
/// gets the id its status line reported, so the same conversation can be reopened.
pub fn with_status_line_id(info: &SessionInfo, usage_dir: &Path) -> Option<SessionInfo> {
    let needs = info.conversation_id.is_none()
        && info.provider == Some(Provider::Claude)
        && info.status != SessionStatus::Exited;
    if !needs {
        return None;
    }
    let id = crate::usage::store::read(usage_dir, &info.id)?.conversation_id?;
    Some(SessionInfo {
        conversation_id: Some(id),
        ..info.clone()
    })
}

#[cfg(test)]
#[path = "journal_tests.rs"]
mod journal_tests;
