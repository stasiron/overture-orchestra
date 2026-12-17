use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::conversations::{record_for, ConversationStore};
use crate::plan::PlanSink;

use crate::pty::{OutputSink, SessionInfo};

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
        if let Some(history) = self.0.try_state::<crate::history::History>() {
            // A failed write only loses a history entry; the session itself is fine.
            let _ = history.on_status(info, crate::pty::now_ms());
        }
        crate::tray::refresh(&self.0);
    }
}
