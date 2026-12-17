//! Git tab cleanup commands: merged step branches and their worktrees.

use tauri::State;

use super::git::dir;
use crate::git::cleanup::{cleanup_candidates, run_cleanup, CleanupItem, CleanupResult};
use crate::git::project::project_snapshot;
use crate::git::snapshot::SnapshotCache;
use crate::pty::{now_ms, SessionManager, SessionStatus};
use crate::state::AppState;
use crate::worktree::WorktreeRegistry;

/// Merged `2o/*` step branches that cleanup may remove.
#[tauri::command(async)]
pub fn git_cleanup_candidates(
    state: State<'_, AppState>,
    registry: State<'_, WorktreeRegistry>,
    cache: State<'_, SnapshotCache>,
    project_id: String,
    repo: String,
) -> Result<Vec<CleanupItem>, String> {
    let cfg = state.snapshot()?;
    let records = registry.for_project(&project_id);
    let snap = project_snapshot(&cfg, &records, &project_id, &repo, &cache, now_ms())?;
    Ok(cleanup_candidates(&snap))
}

/// Removes the chosen items that are still candidates (the UI asked the human first).
#[tauri::command(async)]
pub fn git_cleanup_run(
    state: State<'_, AppState>,
    registry: State<'_, WorktreeRegistry>,
    cache: State<'_, SnapshotCache>,
    sessions: State<'_, SessionManager>,
    project_id: String,
    repo: String,
    items: Vec<CleanupItem>,
) -> Result<Vec<CleanupResult>, String> {
    let cfg = state.snapshot()?;
    let records = registry.for_project(&project_id);
    let fresh = project_snapshot(&cfg, &records, &project_id, &repo, &cache, now_ms())?;
    let busy: Vec<String> = sessions
        .list()
        .into_iter()
        .filter(|s| s.status != SessionStatus::Exited)
        .map(|s| s.cwd)
        .collect();
    let d = dir(&state, &project_id, &repo)?;
    Ok(run_cleanup(
        &d,
        &fresh,
        &items,
        &busy,
        &registry,
        &project_id,
    ))
}
