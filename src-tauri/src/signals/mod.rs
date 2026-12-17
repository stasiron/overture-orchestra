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

/// The state an `agy` status line payload reports: idle or a pending approval = waiting.
pub fn from_status(v: &serde_json::Value) -> Option<SignalState> {
    if v["tool_confirmation_pending"] == true {
        return Some(SignalState::Waiting);
    }
    match v["agent_state"].as_str()? {
        "idle" => Some(SignalState::Waiting),
        "working" => Some(SignalState::Running),
        _ => None,
    }
}

/// Is this terminal input the human answering? A key press or Enter counts; escape sequences
/// alone (focus changes, cursor reports) and longer text without Enter (2O typing a prompt
/// for the human to send) do not.
pub fn is_answer(data: &str) -> bool {
    let plain = strip_ansi_escapes::strip_str(data);
    data.contains('\r') || (!plain.is_empty() && plain.chars().count() <= 2)
}

/// Is this terminal input the human stopping the agent? Esc alone or Ctrl+C; agents stop
/// without a hook then, so nothing else says the turn ended.
pub fn is_interrupt(data: &str) -> bool {
    data == "\x1b" || data == "\x03"
}

/// What the terminal did lately, for `pick_waiting`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Activity {
    pub last_answer_ms: Option<u64>,
    pub last_interrupt_ms: Option<u64>,
    pub last_output_ms: Option<u64>,
    pub now_ms: u64,
}

/// After an answer the agent counts as working only while its terminal shows something
/// (agents redraw a spinner while they work); an Enter on an empty prompt changes nothing.
pub const ANSWER_QUIET_MS: u64 = 6_000;
/// After Esc or Ctrl+C the agent counts as stopped unless a new "running" signal comes this soon.
pub const INTERRUPT_GRACE_MS: u64 = 3_000;

/// Is the session waiting for the human? A signal wins over the terminal heuristic.
/// "running" lasts until a "waiting" signal or a human interrupt that no new "running" follows;
/// a silent terminal (a long build) does not end it.
/// "waiting" lasts until a "running" signal, or until the human answers and the terminal reacts.
pub fn pick_waiting(signal: Option<Signal>, heuristic: bool, a: Activity) -> bool {
    let quiet_since = |from: u64| {
        let last = a.last_output_ms.unwrap_or(0).max(from);
        a.now_ms.saturating_sub(last)
    };
    match signal {
        None => heuristic,
        Some(Signal {
            state: SignalState::Running,
            at_ms,
        }) => a.last_interrupt_ms.is_some_and(|stop| {
            stop >= at_ms && a.now_ms.saturating_sub(stop) >= INTERRUPT_GRACE_MS
        }),
        Some(Signal { at_ms, .. }) => match a.last_answer_ms {
            Some(answer) if answer >= at_ms => quiet_since(answer) >= ANSWER_QUIET_MS,
            _ => true,
        },
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
