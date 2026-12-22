use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::conversations::{record_for, ConversationStore};
use crate::plan::PlanSink;

use crate::pty::{OutputSink, SessionInfo};
use crate::summary::answer::{LocalAnswer, ANSWER_EVENT};
use crate::summary::{SummarySink, SummaryView, UPDATED_EVENT};

#[derive(Serialize, Clone)]
struct OutputPayload<'a> {
    id: &'a str,
    data: &'a str,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PlansChanged<'a> {
    project_id: &'a str,
}

impl PlanSink for TauriSink {
    fn plans_changed(&self, project_id: &str) {
        let _ = self.0.emit("plans-changed", PlansChanged { project_id });
    }
}

/// Sends session events to every window (`session-output`, `session-status`).
pub struct TauriSink(pub AppHandle);

impl OutputSink for TauriSink {
    fn output(&self, id: &str, data: &str) {
        // A window that is closing cannot receive events; nothing to recover.
        let _ = self.0.emit("session-output", OutputPayload { id, data });
    }

    fn status(&self, info: &SessionInfo) {
        let _ = self.0.emit("session-status", info);
        // A failed write only loses a history entry; the session itself is fine.
        if let (Some(c), Some(store)) = (record_for(info), self.0.try_state::<ConversationStore>())
        {
            let _ = store.ensure(c);
        }
        let usage = self.0.try_state::<crate::usage::UsagePaths>();
        let status_dir = usage.as_ref().map(|u| u.dir.as_path());
        if let Some(history) = self.0.try_state::<crate::history::History>() {
            // A failed write only loses a history entry; the session itself is fine.
            let _ = history.on_status(info, crate::pty::now_ms(), status_dir);
        }
        if let Some(journal) = self.0.try_state::<crate::restore::Journal>() {
            let known = status_dir.and_then(|d| crate::restore::with_status_line_id(info, d));
            // A failed write only loses the offer to reopen this session after a restart.
            let _ = journal.on_status(known.as_ref().unwrap_or(info));
        }
        crate::tray::refresh(&self.0);
    }
}

impl SummarySink for TauriSink {
    fn updated(&self, view: &SummaryView) {
        let _ = self.0.emit(UPDATED_EVENT, view);
    }

    fn answered(&self, answer: &LocalAnswer) {
        let _ = self.0.emit(ANSWER_EVENT, answer);
    }

    fn record(&self, record: &crate::history::HistoryRecord) {
        if let Some(history) = self.0.try_state::<crate::history::History>() {
            // A failed write only loses the tokens of one summary.
            let _ = history.log.append(record);
        }
    }
}
