//! `overture-orchestra.exe --signal <signals dir> waiting|running`: the hook command 2O gives
//! to the Claude Code sessions it starts. It prints nothing and always exits 0.

use std::io::Read;
use std::path::Path;

use serde_json::{json, Value};

use super::{write_signal, Signal, SignalState};
use crate::usage::{cli::STATUS_DIR, store};

pub const FLAG: &str = "--signal";

/// Hook events and the state each one means.
const EVENTS: [(&str, &str); 5] = [
    ("SessionStart", "waiting"),
    ("Notification", "waiting"),
    ("Stop", "waiting"),
    ("UserPromptSubmit", "running"),
    ("PostToolUse", "running"),
];

/// Handles the signal mode; `false` means another start.
pub fn run(args: &[String], session: Option<String>, stdin: &mut dyn Read, now_ms: u64) -> bool {
    if args.get(1).map(String::as_str) != Some(FLAG) {
        return false;
    }
    // Claude Code sends the hook's details on stdin; read them all so it never blocks.
    let mut input = String::new();
    let _ = stdin.read_to_string(&mut input);
    let event: Value = serde_json::from_str(&input).unwrap_or(Value::Null);
    // A successful sign-in is a notification too, but nothing waits for the human then.
    if event["notification_type"] == "auth_success" {
        return true;
    }
    let state = match args.get(3).map(String::as_str) {
        Some("waiting") => SignalState::Waiting,
        Some("running") => SignalState::Running,
        _ => return true,
    };
    if let (Some(dir), Some(id)) = (args.get(2), session) {
        if let Some(data) = Path::new(dir).parent() {
            let status = data.join(STATUS_DIR);
            match event["hook_event_name"].as_str() {
                Some("UserPromptSubmit") => {
                    store::start_turn(&status, &id, event["prompt"].as_str().unwrap_or(""));
                }
                Some("SessionStart") => store::forget_ponytail(&status, &id),
                _ => {}
            }
        }
        // A failed write only means 2O falls back to reading the terminal.
        let _ = write_signal(
            Path::new(dir),
            &id,
            Signal {
                state,
                at_ms: now_ms,
            },
        );
    }
    true
}

fn slashes(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// The `hooks` part of the Claude Code settings 2O passes with `--settings`.
pub fn hooks_json(exe: &Path, dir: &Path) -> Value {
    let mut hooks = serde_json::Map::new();
    for (event, state) in EVENTS {
        let command = format!("\"{}\" {FLAG} \"{}\" {state}", slashes(exe), slashes(dir));
        let mut group = json!({ "hooks": [{ "type": "command", "command": command }] });
        match event {
            "PostToolUse" => group["matcher"] = json!("*"),
            // Not after an automatic compaction: the agent keeps working then.
            "SessionStart" => group["matcher"] = json!("startup|resume|clear"),
            _ => {}
        }
        hooks.insert(event.to_string(), json!([group]));
    }
    Value::Object(hooks)
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
