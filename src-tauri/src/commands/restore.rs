//! Reopening the terminals that were open when 2O last closed; the human clicks Restore.

use tauri::State;

use crate::pty::SessionManager;
use crate::restore::{restore_all, OpenSession, Pending, RestoreResult};
use crate::state::AppState;
use crate::usage::UsagePaths;

/// Sessions of the last run still waiting for Restore or Dismiss (none when turned off in Settings).
#[tauri::command]
pub fn restore_pending(
    state: State<'_, AppState>,
    pending: State<'_, Pending>,
) -> Result<Vec<OpenSession>, String> {
    let on = state.snapshot()?.ui.restore_sessions;
    Ok(if on { pending.list() } else { Vec::new() })
}

/// Reopens the chosen sessions; the others are dropped from the list.
#[tauri::command]
pub fn restore_sessions(
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    pending: State<'_, Pending>,
    items: Vec<OpenSession>,
) -> Result<Vec<RestoreResult>, String> {
    let cfg = state.snapshot()?;
    pending.clear();
    Ok(restore_all(&cfg, &sessions, &usage, &items))
}

#[tauri::command]
pub fn restore_dismiss(pending: State<'_, Pending>) {
    pending.clear();
}
