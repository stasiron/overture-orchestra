use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};

use super::attention::AttentionDetector;
use super::ring::{Ring, RING_CAPACITY};
use super::threads::{spawn_control, spawn_reader};
use super::{OutputSink, SessionInfo};
use crate::command::CommandSpec;

/// Lock that survives a panicked holder: the data is still usable for display.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// One running (or finished) program in a pseudo terminal.
pub struct Entry {
    pub(super) info: Mutex<SessionInfo>,
    pub(super) writer: Mutex<Box<dyn Write + Send>>,
    pub(super) master: Mutex<Option<Box<dyn MasterPty + Send>>>,
    pub(super) killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    pub(super) ring: Mutex<Ring>,
    pub(super) attention: Mutex<AttentionDetector>,
    /// Folder of hook signals (see `crate::signals`); None = heuristic only.
    pub(super) signals: Option<PathBuf>,
    /// When the human last answered in this terminal (0 = never; see `signals::is_answer`).
    last_answer_ms: AtomicU64,
    /// When the human last pressed Esc or Ctrl+C (0 = never; see `signals::is_interrupt`).
    last_interrupt_ms: AtomicU64,
    sink: Arc<dyn OutputSink>,
}

/// Session id in the program's environment; 2O's status line command reads it.
pub const SESSION_ENV: &str = "O2_SESSION";

pub fn pty_size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.max(2),
        cols: cols.max(10),
        pixel_width: 0,
        pixel_height: 0,
    }
}

impl Entry {
    pub fn spawn(
        spec: &CommandSpec,
        info: SessionInfo,
        size: PtySize,
        sink: Arc<dyn OutputSink>,
        signals: Option<PathBuf>,
    ) -> Result<Arc<Entry>, String> {
        let pair = native_pty_system().openpty(size).map_err(msg)?;
        let mut cmd = CommandBuilder::new(&spec.program);
        cmd.args(&spec.args);
        cmd.cwd(&spec.cwd);
        cmd.env("TERM", "xterm-256color");
        cmd.env(SESSION_ENV, &info.id);
        let child = pair.slave.spawn_command(cmd).map_err(msg)?;
        drop(pair.slave);
        let reader = pair.master.try_clone_reader().map_err(msg)?;
        let writer = pair.master.take_writer().map_err(msg)?;
        let entry = Arc::new(Entry {
            info: Mutex::new(info),
            writer: Mutex::new(writer),
            master: Mutex::new(Some(pair.master)),
            killer: Mutex::new(child.clone_killer()),
            ring: Mutex::new(Ring::new(RING_CAPACITY)),
            attention: Mutex::new(AttentionDetector::new()),
            signals,
            last_answer_ms: AtomicU64::new(0),
            last_interrupt_ms: AtomicU64::new(0),
            sink: sink.clone(),
        });
        spawn_reader(entry.clone(), reader, sink.clone());
        spawn_control(entry.clone(), child, sink);
        Ok(entry)
    }

    pub fn info(&self) -> SessionInfo {
        lock(&self.info).clone()
    }

    pub fn last_answer_ms(&self) -> Option<u64> {
        Some(self.last_answer_ms.load(Ordering::Relaxed)).filter(|&t| t > 0)
    }

    pub fn last_interrupt_ms(&self) -> Option<u64> {
        Some(self.last_interrupt_ms.load(Ordering::Relaxed)).filter(|&t| t > 0)
    }

    pub fn write(&self, data: &str) -> std::io::Result<()> {
        let now = super::now_ms();
        if crate::signals::is_answer(data) {
            self.last_answer_ms.store(now, Ordering::Relaxed);
        }
        if crate::signals::is_interrupt(data) {
            self.last_interrupt_ms.store(now, Ordering::Relaxed);
        }
        {
            let mut w = lock(&self.writer);
            w.write_all(data.as_bytes())?;
            w.flush()?;
        }
        if data.contains('\r') {
            self.mark_history();
        }
        Ok(())
    }

    /// The human sent the first message: the conversation now exists for the agent.
    fn mark_history(&self) {
        let info = {
            let mut info = lock(&self.info);
            if info.has_history {
                return;
            }
            info.has_history = true;
            info.clone()
        };
        self.sink.status(&info);
    }

    pub fn resize(&self, size: PtySize) -> Result<(), String> {
        match lock(&self.master).as_ref() {
            Some(m) => m.resize(size).map_err(|e| e.to_string()),
            None => Ok(()),
        }
    }

    pub fn kill(&self) {
        // Already exited is fine; there is nothing else to do with the error.
        let _ = lock(&self.killer).kill();
    }

    pub fn snapshot(&self) -> String {
        lock(&self.ring).snapshot()
    }
}

/// portable-pty returns `anyhow::Error`; only its message is needed here.
fn msg<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}
