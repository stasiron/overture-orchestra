use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::conversations::{record_for, ConversationStore};

use crate::pty::{OutputSink, SessionInfo};

#[derive(Serialize, Clone)]
struct OutputPayload<'a> {
    id: &'a str,
    data: &'a str,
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
        crate::tray::refresh(&self.0);
    }
}
