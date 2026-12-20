//! History tab commands: past sessions, per-agent numbers and tokens from 2O's own history files.

use tauri::State;

use crate::history::stats::{agent_stats as stats_of, summarize, AgentStats, SessionSummary};
use crate::history::tokens::{from_ms, token_stats, TokenStats};
use crate::history::History;

fn sessions(history: &History, project_id: Option<&str>, from_ms: u64) -> Vec<SessionSummary> {
    let mut all = summarize(&history.log.read_since(from_ms));
    if let Some(p) = project_id {
        all.retain(|s| s.project_id == p);
    }
    all
}

/// Sessions started at or after `from_ms`, newest first; one project or all.
#[tauri::command(async)]
pub fn history_list(
    history: State<'_, History>,
    project_id: Option<String>,
    from_ms: u64,
) -> Vec<SessionSummary> {
    sessions(&history, project_id.as_deref(), from_ms)
}

/// Per-agent numbers for the same range; one project or all.
#[tauri::command(async)]
pub fn agent_stats(
    history: State<'_, History>,
    project_id: Option<String>,
    from_ms: u64,
) -> Vec<AgentStats> {
    stats_of(&sessions(&history, project_id.as_deref(), from_ms))
}

/// Tokens per project and model over the last `days` days; one project or all.
#[tauri::command(async)]
pub fn history_tokens(
    history: State<'_, History>,
    project_id: Option<String>,
    days: u32,
) -> Vec<TokenStats> {
    let mut records = history.log.read_since(from_ms(days, crate::pty::now_ms()));
    if let Some(p) = project_id {
        records.retain(|r| r.project_id == p);
    }
    token_stats(&records)
}
