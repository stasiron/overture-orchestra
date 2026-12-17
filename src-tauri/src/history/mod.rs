//! Session history kept by 2O on this computer: what ran, where, how long, how it ended.
//! Only what 2O itself sees (its own sessions' status); the agents' files are never read.

pub mod log;

use serde::{Deserialize, Serialize};

use crate::pty::SessionKind;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HistoryEvent {
    Started,
    Waiting,
    Resumed,
    Exited,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryRecord {
    pub ts_ms: u64,
    pub session_id: String,
    pub project_id: String,
    pub agent_id: Option<String>,
    pub kind: SessionKind,
    pub plan_id: Option<String>,
    pub step: Option<u32>,
    pub title: String,
    pub event: HistoryEvent,
    pub exit_code: Option<i32>,
}

pub use log::HistoryLog;
