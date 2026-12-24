//! Session history kept by 2O on this computer: what ran, where, how long, how it ended.
//! Only what 2O itself sees (its own sessions' status); the agents' files are never read.

pub mod bugs;
pub mod cost;
pub mod cost_plans;
pub mod cost_skills;
pub mod log;
pub mod stats;
pub mod tokens;
pub mod tracker;

use serde::{Deserialize, Serialize};

use crate::config::SkillChoice;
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
    /// Claude: the conversation id (given by 2O or read from its status line); None = unknown.
    #[serde(default)]
    pub conversation_id: Option<String>,
    /// The session's folder (a step's worktree); None in records of older 2O versions.
    #[serde(default)]
    pub cwd: Option<String>,
    /// From the session's status line, at `Waiting` and `Exited`; None = unknown. agy: conversation
    /// totals. Claude Code: only the last response, so they are never summed for it.
    #[serde(default)]
    pub input_tokens: Option<u64>,
    #[serde(default)]
    pub output_tokens: Option<u64>,
    /// The model the status line named at that point.
    #[serde(default)]
    pub model: Option<String>,
    /// The status line's cost so far, at every event after `Started`; `/clear` starts it again.
    #[serde(default)]
    pub cost_usd: Option<f64>,
    /// The skills and levels the session was started with.
    #[serde(default)]
    pub skills: SkillChoice,
}

/// Session ids of the local model's work (summaries, chat answers) start with this.
pub const SUMMARY_PREFIX: &str = "summary-";

impl HistoryRecord {
    /// One summary of `what` (a branch, "commit abc1234") by the local model.
    pub fn summary(project_id: &str, what: &str, model: &str, ts_ms: u64) -> Self {
        Self::local_model(project_id, &format!("Summary: {what}"), model, ts_ms)
    }

    /// One answer of the local model (Ollama): its model and tokens count in History, but it is not a
    /// session, so the session list leaves it out (`is_summary`). `title` must not quote what was asked.
    pub fn local_model(project_id: &str, title: &str, model: &str, ts_ms: u64) -> Self {
        Self {
            ts_ms,
            session_id: format!("{SUMMARY_PREFIX}{}", uuid::Uuid::new_v4()),
            project_id: project_id.into(),
            agent_id: None,
            kind: SessionKind::Manual,
            plan_id: None,
            step: None,
            title: title.into(),
            event: HistoryEvent::Exited,
            exit_code: Some(0),
            conversation_id: None,
            cwd: None,
            input_tokens: None,
            output_tokens: None,
            model: Some(model.into()),
            cost_usd: None,
            skills: SkillChoice::default(),
        }
    }

    pub fn is_summary(&self) -> bool {
        self.session_id.starts_with(SUMMARY_PREFIX)
    }
}

pub use log::HistoryLog;
pub use tracker::HistoryTracker;

/// The app's history: the log on disk and the last status of each live session.
pub struct History {
    pub log: HistoryLog,
    tracker: HistoryTracker,
}

impl History {
    /// Opens the history folder and removes months older than the kept range.
    pub fn open(dir: std::path::PathBuf, now_ms: u64) -> Self {
        let log = HistoryLog::new(dir);
        log.prune(now_ms);
        Self {
            log,
            tracker: HistoryTracker::default(),
        }
    }

    /// Records the events a session status update stands for; `status_dir` is the folder
    /// of the status line reports (where a continued Claude conversation tells its id).
    pub fn on_status(
        &self,
        info: &crate::pty::SessionInfo,
        now_ms: u64,
        status_dir: Option<&std::path::Path>,
    ) -> Result<(), String> {
        for r in self.tracker.observe(info, now_ms, status_dir) {
            self.log.append(&r)?;
        }
        Ok(())
    }
}
