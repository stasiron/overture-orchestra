//! History tab commands: past sessions, per-agent numbers and tokens from 2O's own history files.

use tauri::State;

use crate::history::cost::{cost_report, CostReport};
use crate::history::stats::{agent_stats as stats_of, summarize, AgentStats, SessionSummary};
use crate::history::tokens::{from_ms, token_stats, TokenStats};
use crate::history::{bugs, History, HistoryRecord};
use crate::state::AppState;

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

fn last_days(history: &History, project_id: Option<&str>, days: u32) -> Vec<HistoryRecord> {
    let mut records = history.log.read_since(from_ms(days, crate::pty::now_ms()));
    if let Some(p) = project_id {
        records.retain(|r| r.project_id == p);
    }
    records
}

/// Tokens and cost per project and model over the last `days` days; one project or all.
#[tauri::command(async)]
pub fn history_tokens(
    state: State<'_, AppState>,
    history: State<'_, History>,
    project_id: Option<String>,
    days: u32,
) -> Result<Vec<TokenStats>, String> {
    let records = last_days(&history, project_id.as_deref(), days);
    Ok(token_stats(&records, &state.snapshot()?.agents))
}

/// Cost and results per plan and per skill level over the same range and scope.
#[tauri::command(async)]
pub fn history_costs(
    state: State<'_, AppState>,
    history: State<'_, History>,
    project_id: Option<String>,
    days: u32,
) -> Result<CostReport, String> {
    let records = last_days(&history, project_id.as_deref(), days);
    let cfg = state.snapshot()?;
    let scope = cfg
        .projects
        .iter()
        .filter(|p| project_id.as_ref().is_none_or(|id| *id == p.id));
    Ok(cost_report(&records, &bugs::read(scope)))
}
