//! Turns session status updates into history events (only real changes are recorded).

use std::collections::HashMap;
use std::sync::Mutex;

use super::{HistoryEvent, HistoryRecord};
use crate::pty::{SessionInfo, SessionStatus};

#[derive(Default)]
pub struct HistoryTracker {
    last: Mutex<HashMap<String, SessionStatus>>,
}

fn record(info: &SessionInfo, ts_ms: u64, event: HistoryEvent) -> HistoryRecord {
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
    }
}

impl HistoryTracker {
    /// Events for this update: a new session is `Started` (plus where it already is),
    /// Running→Waiting is `Waiting`, Waiting→Running is `Resumed`, the first Exited is `Exited`.
    pub fn observe(&self, info: &SessionInfo, now_ms: u64) -> Vec<HistoryRecord> {
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let prev = last.insert(info.id.clone(), info.status.clone());
        let mut out = Vec::new();
        let prev = match prev {
            Some(p) => p,
            None => {
                out.push(record(
                    info,
                    info.started_at_ms.min(now_ms),
                    HistoryEvent::Started,
                ));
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
        if prev == SessionStatus::Exited {
            // An exited session never comes back; keep it marked as exited.
            last.insert(info.id.clone(), SessionStatus::Exited);
        }
        out.extend(event.map(|e| record(info, now_ms, e)));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(status: SessionStatus) -> SessionInfo {
        SessionInfo {
            id: "s1".into(),
            project_id: "p".into(),
            agent_id: Some("claude-opus".into()),
            plan_id: Some("demo".into()),
            step: Some(3),
            started_at_ms: 100,
            status,
            ..Default::default()
        }
    }

    fn events(t: &HistoryTracker, s: SessionStatus, now: u64) -> Vec<HistoryEvent> {
        t.observe(&info(s), now).iter().map(|r| r.event).collect()
    }

    #[test]
    fn a_session_lifetime_gives_one_event_per_change() {
        let t = HistoryTracker::default();
        let first = t.observe(&info(SessionStatus::Running), 150);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].event, HistoryEvent::Started);
        assert_eq!(first[0].ts_ms, 100);
        assert_eq!(first[0].step, Some(3));
        assert!(events(&t, SessionStatus::Running, 200).is_empty());
        assert_eq!(
            events(&t, SessionStatus::Waiting, 300),
            [HistoryEvent::Waiting]
        );
        assert_eq!(
            events(&t, SessionStatus::Running, 400),
            [HistoryEvent::Resumed]
        );
        assert_eq!(
            events(&t, SessionStatus::Exited, 500),
            [HistoryEvent::Exited]
        );
        assert!(events(&t, SessionStatus::Exited, 600).is_empty());
        assert!(events(&t, SessionStatus::Running, 700).is_empty());
    }

    #[test]
    fn exit_from_waiting_and_unseen_sessions_are_recorded() {
        let t = HistoryTracker::default();
        assert_eq!(
            events(&t, SessionStatus::Waiting, 200),
            [HistoryEvent::Started, HistoryEvent::Waiting]
        );
        assert_eq!(
            events(&t, SessionStatus::Exited, 300),
            [HistoryEvent::Exited]
        );
        let u = HistoryTracker::default();
        assert_eq!(
            events(&u, SessionStatus::Exited, 50),
            [HistoryEvent::Started, HistoryEvent::Exited]
        );
    }
}
