//! Turns session status updates into history events (only real changes are recorded).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use super::{HistoryEvent, HistoryRecord};
use crate::config::Provider;
use crate::pty::{SessionInfo, SessionStatus};

/// What the tracker remembers of a live session.
struct Seen {
    status: SessionStatus,
    /// The conversation id once known; an exited session no longer has a status line to ask.
    conversation_id: Option<String>,
}

#[derive(Default)]
pub struct HistoryTracker {
    last: Mutex<HashMap<String, Seen>>,
}

fn record(
    info: &SessionInfo,
    ts_ms: u64,
    event: HistoryEvent,
    conversation_id: &Option<String>,
) -> HistoryRecord {
    HistoryRecord {
        ts_ms,
        session_id: info.id.clone(),
        project_id: info.project_id.clone(),
        agent_id: info.agent_id.clone(),
        kind: info.kind.clone(),
        plan_id: info.plan_id.clone(),
        step: info.step,
        title: info.title.clone(),
        event,
        exit_code: info.exit_code,
        conversation_id: conversation_id.clone(),
        cwd: (!info.cwd.is_empty()).then(|| info.cwd.clone()),
    }
}

/// The id of a Claude conversation 2O did not start itself (continued or picked),
/// as its status line reported it.
fn status_line_id(info: &SessionInfo, status_dir: Option<&Path>) -> Option<String> {
    if info.provider != Some(Provider::Claude) {
        return None;
    }
    crate::usage::store::read(status_dir?, &info.id)?.conversation_id
}

impl HistoryTracker {
    /// Events for this update: a new session is `Started` (plus where it already is),
    /// Running→Waiting is `Waiting`, Waiting→Running is `Resumed`, the first Exited is `Exited`.
    /// Each record carries the conversation id known so far (from the session or its status line).
    pub fn observe(
        &self,
        info: &SessionInfo,
        now_ms: u64,
        status_dir: Option<&Path>,
    ) -> Vec<HistoryRecord> {
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let seen = last.remove(&info.id);
        let mut known = info
            .conversation_id
            .clone()
            .or_else(|| seen.as_ref().and_then(|s| s.conversation_id.clone()));
        let mut events = Vec::new();
        let prev = match seen {
            Some(s) => s.status,
            None => {
                events.push((info.started_at_ms.min(now_ms), HistoryEvent::Started));
                SessionStatus::Running
            }
        };
        let event = match (&prev, &info.status) {
            (SessionStatus::Running, SessionStatus::Waiting) => Some(HistoryEvent::Waiting),
            (SessionStatus::Waiting, SessionStatus::Running) => Some(HistoryEvent::Resumed),
            (SessionStatus::Exited, _) => None,
            (_, SessionStatus::Exited) => Some(HistoryEvent::Exited),
            _ => None,
        };
        events.extend(event.map(|e| (now_ms, e)));
        if known.is_none() && !events.is_empty() {
            known = status_line_id(info, status_dir);
        }
        // An exited session never comes back; keep it marked as exited.
        let status = if prev == SessionStatus::Exited {
            SessionStatus::Exited
        } else {
            info.status.clone()
        };
        let out = events
            .into_iter()
            .map(|(ts, e)| record(info, ts, e, &known))
            .collect();
        last.insert(
            info.id.clone(),
            Seen {
                status,
                conversation_id: known,
            },
        );
        out
    }
}

#[cfg(test)]
#[path = "tracker_tests.rs"]
mod tests;
