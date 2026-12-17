//! Exact "waiting for you" signals of Claude Code sessions started by 2O.
//! Claude Code runs `overture-orchestra.exe --signal …` from hooks given in the one-off
//! `--settings` file; it writes the session's last state to `<signals dir>/<session>.json`.

pub mod cli;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Folder name inside the app's local data folder.
pub const DIR: &str = "signals";
/// Signals older than this are deleted when 2O starts.
pub const KEEP_MS: u64 = 7 * 24 * 3600 * 1000;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SignalState {
    Waiting,
    Running,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Signal {
    pub state: SignalState,
    pub at_ms: u64,
}

fn file(dir: &Path, session_id: &str) -> Option<PathBuf> {
    let safe = !session_id.is_empty()
        && session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');
    safe.then(|| dir.join(format!("{session_id}.json")))
}

pub fn write_signal(dir: &Path, session_id: &str, s: Signal) -> Result<(), String> {
    let path = file(dir, session_id).ok_or("Bad session id")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string(&s).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// The session's last signal; None when its agent sends none (not Claude, or hooks off).
pub fn read_signal(dir: &Path, session_id: &str) -> Option<Signal> {
    let text = std::fs::read_to_string(file(dir, session_id)?).ok()?;
    serde_json::from_str(&text).ok()
}

/// Deletes signal files older than `KEEP_MS`.
pub fn prune(dir: &Path, now_ms: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let old = std::fs::read_to_string(e.path())
            .ok()
            .and_then(|t| serde_json::from_str::<Signal>(&t).ok())
            .is_some_and(|s| now_ms.saturating_sub(s.at_ms) > KEEP_MS);
        if old {
            // A file that cannot be removed is only kept a little longer.
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Output this long after a "waiting" signal means the agent works again
/// (e.g. the human approved a tool that is now running).
pub const OUTPUT_GRACE_MS: u64 = 3000;

/// Is the session waiting for the human? A signal wins over the terminal heuristic.
pub fn pick_waiting(signal: Option<Signal>, heuristic: bool, last_output_ms: Option<u64>) -> bool {
    match signal {
        None => heuristic,
        Some(Signal {
            state: SignalState::Running,
            ..
        }) => false,
        Some(Signal { at_ms, .. }) => last_output_ms.is_none_or(|o| o <= at_ms + OUTPUT_GRACE_MS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: Signal = Signal {
        state: SignalState::Waiting,
        at_ms: 5,
    };

    #[test]
    fn writes_reads_and_rejects_bad_ids() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(read_signal(dir.path(), "s-1"), None);
        write_signal(dir.path(), "s-1", W).unwrap();
        assert_eq!(read_signal(dir.path(), "s-1"), Some(W));
        assert!(write_signal(dir.path(), "../x", W).is_err());
        assert_eq!(read_signal(dir.path(), ""), None);
    }

    #[test]
    fn signals_win_over_the_heuristic() {
        let running = Signal {
            state: SignalState::Running,
            ..W
        };
        assert!(pick_waiting(None, true, Some(1)));
        assert!(!pick_waiting(None, false, Some(1)));
        assert!(!pick_waiting(Some(running), true, Some(1)));
        assert!(pick_waiting(Some(W), false, None));
        assert!(pick_waiting(Some(W), false, Some(5 + OUTPUT_GRACE_MS)));
        assert!(!pick_waiting(Some(W), true, Some(6 + OUTPUT_GRACE_MS)));
    }

    #[test]
    fn prune_removes_only_old_signals() {
        let dir = tempfile::tempdir().unwrap();
        write_signal(dir.path(), "old", W).unwrap();
        let fresh = Signal {
            at_ms: KEEP_MS,
            ..W
        };
        write_signal(dir.path(), "new", fresh).unwrap();
        prune(dir.path(), KEEP_MS + 10);
        assert_eq!(read_signal(dir.path(), "old"), None);
        assert_eq!(read_signal(dir.path(), "new"), Some(fresh));
    }
}
