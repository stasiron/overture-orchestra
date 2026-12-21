use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::entry::{lock, pty_size, Entry};
use super::limit::counts_toward_limit;
use super::{now_ms, OutputSink, SessionInfo, SessionKind, SessionStatus};
use crate::command::CommandSpec;
use crate::config::Provider;

#[derive(Debug, thiserror::Error)]
pub enum PtyError {
    #[error("Session not found: {0}")]
    NotFound(String),
    #[error("Limit reached: {limit} {provider:?} tasks are already running")]
    Limit { provider: Provider, limit: u32 },
    #[error("Could not start terminal: {0}")]
    Spawn(String),
    #[error("Terminal I/O failed: {0}")]
    Io(String),
}

/// All terminal sessions of the app. Events go to the sink; nothing here knows Tauri.
pub struct SessionManager {
    sink: Arc<dyn OutputSink>,
    sessions: Mutex<HashMap<String, Arc<Entry>>>,
    signals: Option<PathBuf>,
}

fn is_live_task(e: &Entry, provider: &Provider) -> bool {
    counts_toward_limit(&e.info(), provider)
}

impl SessionManager {
    pub fn new(sink: Arc<dyn OutputSink>) -> Self {
        Self {
            sink,
            sessions: Mutex::new(HashMap::new()),
            signals: None,
        }
    }

    /// Reads hook signals from `dir` (see `crate::signals`) before the terminal heuristic.
    pub fn with_signals(mut self, dir: PathBuf) -> Self {
        self.signals = Some(dir);
        self
    }

    /// `limit` applies only to Task sessions and counts live tasks of the same
    /// provider; `None` skips the check (the user's "Run anyway").
    pub fn start(
        &self,
        spec: CommandSpec,
        mut meta: SessionInfo,
        cols: u16,
        rows: u16,
        limit: Option<u32>,
    ) -> Result<SessionInfo, PtyError> {
        let mut sessions = lock(&self.sessions);
        if let (SessionKind::Task, Some(limit), Some(p)) = (&meta.kind, limit, &meta.provider) {
            let live = sessions.values().filter(|e| is_live_task(e, p)).count();
            if live >= limit as usize {
                return Err(PtyError::Limit {
                    provider: p.clone(),
                    limit,
                });
            }
        }
        // A caller may name the session first (e.g. its own agy settings file).
        if meta.id.is_empty() {
            meta.id = uuid::Uuid::new_v4().to_string();
        }
        meta.status = SessionStatus::Running;
        meta.exit_code = None;
        meta.started_at_ms = now_ms();
        meta.cwd = spec.cwd.to_string_lossy().to_string();
        let size = pty_size(cols, rows);
        let entry = Entry::spawn(
            &spec,
            meta.clone(),
            size,
            self.sink.clone(),
            self.signals.clone(),
        )
        .map_err(PtyError::Spawn)?;
        sessions.insert(meta.id.clone(), entry);
        drop(sessions);
        self.sink.status(&meta);
        Ok(meta)
    }

    fn get(&self, id: &str) -> Result<Arc<Entry>, PtyError> {
        lock(&self.sessions)
            .get(id)
            .cloned()
            .ok_or_else(|| PtyError::NotFound(id.to_string()))
    }

    pub fn write(&self, id: &str, data: &str) -> Result<(), PtyError> {
        self.get(id)?
            .write(data)
            .map_err(|e| PtyError::Io(e.to_string()))
    }

    pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<(), PtyError> {
        self.get(id)?
            .resize(pty_size(cols, rows))
            .map_err(PtyError::Io)
    }

    /// Ends the program and forgets the session; its Exited event still arrives.
    pub fn kill(&self, id: &str) -> Result<(), PtyError> {
        let entry = lock(&self.sessions)
            .remove(id)
            .ok_or_else(|| PtyError::NotFound(id.to_string()))?;
        entry.kill();
        Ok(())
    }

    pub fn kill_all(&self) {
        let all: Vec<Arc<Entry>> = lock(&self.sessions).drain().map(|(_, e)| e).collect();
        for e in all {
            e.kill();
        }
    }

    pub fn list(&self) -> Vec<SessionInfo> {
        let mut out: Vec<SessionInfo> = lock(&self.sessions).values().map(|e| e.info()).collect();
        out.sort_by_key(|i| i.started_at_ms);
        out
    }

    pub fn snapshot(&self, id: &str) -> Option<String> {
        self.get(id).ok().map(|e| e.snapshot())
    }

    pub fn running_tasks(&self, provider: &Provider) -> usize {
        lock(&self.sessions)
            .values()
            .filter(|e| is_live_task(e, provider))
            .count()
    }

    /// (running, waiting) — for the tray menu and tooltip.
    pub fn summary(&self) -> (usize, usize) {
        let list = self.list();
        let count = |s: SessionStatus| list.iter().filter(|i| i.status == s).count();
        (count(SessionStatus::Running), count(SessionStatus::Waiting))
    }
}
