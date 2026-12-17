//! Journal of the terminals open in 2O (`open-sessions.json`). Every change is written at
//! once, so after Quit, a computer restart or a crash the list of open sessions is still there.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use super::OpenSession;
use crate::pty::{SessionInfo, SessionStatus};

pub const FILE: &str = "open-sessions.json";

pub struct Journal {
    path: PathBuf,
    items: Mutex<Vec<OpenSession>>,
    frozen: AtomicBool,
}

fn read(path: &Path) -> Vec<OpenSession> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Atomic: a temporary file renamed over the journal, so a crash never leaves half a file.
fn write(path: &Path, items: &[OpenSession]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

impl Journal {
    /// Starts with no sessions in memory; the entries of the last run stay on disk until `take`.
    pub fn open(path: PathBuf) -> Self {
        Self {
            path,
            items: Mutex::new(Vec::new()),
            frozen: AtomicBool::new(false),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<OpenSession>> {
        self.items.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn on_status(&self, info: &SessionInfo) -> Result<(), String> {
        self.observe(info, crate::pty::now_ms())
    }

    /// Start or change → the entry is added or updated; exited (closed by the human,
    /// or the agent ended) → removed. After `freeze` nothing changes any more.
    pub fn observe(&self, info: &SessionInfo, now_ms: u64) -> Result<(), String> {
        let mut items = self.lock();
        if self.frozen.load(Ordering::SeqCst) {
            return Ok(());
        }
        let at = items.iter().position(|s| s.session_id == info.id);
        if info.status == SessionStatus::Exited {
            let Some(i) = at else { return Ok(()) };
            items.remove(i);
            return write(&self.path, &items);
        }
        let mut entry = OpenSession::from_info(info, now_ms);
        match at {
            Some(i) => {
                let old = &items[i];
                // The status line's id is not in SessionInfo; keep it once known.
                entry.conversation_id = entry.conversation_id.or(old.conversation_id.clone());
                let same = OpenSession {
                    closed_at_ms: old.closed_at_ms,
                    ..entry.clone()
                } == *old;
                if same {
                    return Ok(());
                }
                items[i] = entry;
            }
            None => items.push(entry),
        }
        write(&self.path, &items)
    }

    /// Before Quit kills the sessions: their "exited" events no longer clear the entries.
    pub fn freeze(&self) -> Result<(), String> {
        let mut items = self.lock();
        if self.frozen.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let now = crate::pty::now_ms();
        for s in items.iter_mut() {
            s.closed_at_ms = now;
        }
        write(&self.path, &items)
    }

    /// Once at start, before any session: the sessions of the last run. The file then holds
    /// only this run's sessions.
    pub fn take(&self) -> Vec<OpenSession> {
        let items = self.lock();
        let last = read(&self.path);
        // Without a successful write the same list is offered again next time; harmless.
        let _ = write(&self.path, &items);
        last
    }

    pub fn list(&self) -> Vec<OpenSession> {
        self.lock().clone()
    }
}
