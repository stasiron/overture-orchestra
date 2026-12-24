//! `overture-orchestra.exe --statusline <status dir>`: the status line command 2O gives
//! to the Claude Code and `agy` sessions it starts. The agent runs it and shows what it prints.

use std::io::{Read, Write};
use std::path::Path;

use super::{line, parse, store, UsagePaths};
use crate::signals::{self, Signal};

pub const FLAG: &str = "--statusline";
pub const SETTINGS_FILE: &str = "claude-settings.json";
pub const CLAUDE_SETTINGS_DIR: &str = "claude-settings";
pub const AGY_SETTINGS_FILE: &str = "agy-settings.json";
pub const STATUS_DIR: &str = "status";

/// Handles the status line mode; `false` means a normal app start.
pub fn run(
    args: &[String],
    session: Option<String>,
    stdin: &mut dyn Read,
    out: &mut dyn Write,
    now_ms: u64,
) -> bool {
    if args.get(1).map(String::as_str) != Some(FLAG) {
        return false;
    }
    let mut json = String::new();
    let _ = stdin.read_to_string(&mut json);
    let mut report = session.and_then(|s| parse(&json, &s, now_ms));
    if let (Some(r), Some(dir)) = (&mut report, args.get(2)) {
        // The prompt hook wrote these; the status line knows nothing of them.
        if let Some(old) = store::read(Path::new(dir), &r.session_id) {
            r.turn_start_usd = old.turn_start_usd;
            r.ponytail = old.ponytail;
        }
        // A failed write only means the 2O card shows older numbers.
        let _ = store::write(Path::new(dir), r);
        // `agy` says whether it works or waits; Claude sends no such field (its hooks do).
        let state = serde_json::from_str(&json)
            .ok()
            .and_then(|v| signals::from_status(&v));
        if let (Some(state), Some(parent)) = (state, Path::new(dir).parent()) {
            let signal = Signal {
                state,
                at_ms: now_ms,
            };
            let _ = signals::write_signal(&parent.join(signals::DIR), &r.session_id, signal);
        }
    }
    let _ = writeln!(out, "{}", line(report.as_ref()));
    true
}

fn slashes(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Claude Code settings 2O passes with `--settings`: the status line and the signal hooks.
pub fn settings_json(exe: &Path, dir: &Path, signals: &Path) -> String {
    let command = format!("\"{}\" {FLAG} \"{}\"", slashes(exe), slashes(dir));
    serde_json::json!({
        "statusLine": { "type": "command", "command": command, "padding": 0 },
        "hooks": crate::signals::cli::hooks_json(exe, signals),
    })
    .to_string()
}

/// `agy` settings: only the status line. agy passes a quoted command to cmd wrongly,
/// so paths without spaces stay unquoted.
pub fn agy_settings_json(exe: &Path, dir: &Path) -> String {
    let arg = |p: &Path| {
        let s = slashes(p);
        if s.contains(' ') {
            format!("\"{s}\"")
        } else {
            s
        }
    };
    let command = format!("{} {FLAG} {}", arg(exe), arg(dir));
    serde_json::json!({ "statusLine": { "type": "command", "command": command } }).to_string()
}

/// Removes per-session Claude settings files older than `store::KEEP_MS` (7 days).
/// Newer files stay: a session moved to Windows Terminal may still be running.
pub fn prune_claude_settings(dir: &Path, now_ms: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let modified_ms = e
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64);
        if modified_ms.is_some_and(|t| now_ms.saturating_sub(t) > store::KEEP_MS) {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Writes both settings files and prepares the status and signal folders.
pub fn prepare(data_dir: &Path, exe: &Path, now_ms: u64) -> Result<UsagePaths, String> {
    let dir = data_dir.join(STATUS_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    store::prune(&dir, now_ms);
    let signals = data_dir.join(crate::signals::DIR);
    std::fs::create_dir_all(&signals).map_err(|e| e.to_string())?;
    crate::signals::prune(&signals, now_ms);
    let settings = data_dir.join(SETTINGS_FILE);
    let json = settings_json(exe, &dir, &signals);
    std::fs::write(&settings, json).map_err(|e| e.to_string())?;
    let agy = data_dir.join(AGY_SETTINGS_FILE);
    std::fs::write(&agy, agy_settings_json(exe, &dir)).map_err(|e| e.to_string())?;
    Ok(UsagePaths {
        settings: Some(settings),
        agy_settings: Some(agy),
        dir,
    })
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
