//! Git tab commands. They run git, so they run off the UI thread (`async`).

use std::path::PathBuf;

use tauri::State;

use crate::git::cleanup::{cleanup_candidates, run_cleanup, CleanupItem, CleanupResult};
use crate::git::commits::{branch_commits, diff_stat, DiffStat};
use crate::git::github::{list_prs, PrInfo};
use crate::git::graph::{graph_log, GraphCommit};
use crate::git::project::{check_branch, find_project, project_snapshot, repo_path};
use crate::git::snapshot::{RepoSnapshot, SnapshotCache};
use crate::git::CommitInfo;
use crate::plan::repos::plan_repos;
use crate::pty::{now_ms, SessionManager, SessionStatus};
use crate::state::AppState;
use crate::worktree::WorktreeRegistry;

fn dir(state: &AppState, project_id: &str, repo: &str) -> Result<PathBuf, String> {
    let cfg = state.snapshot()?;
    repo_path(find_project(&cfg, project_id)?, repo)
}

/// "" (the project folder) and the submodule paths.
#[tauri::command(async)]
pub fn git_repos(state: State<'_, AppState>, project_id: String) -> Result<Vec<String>, String> {
    let cfg = state.snapshot()?;
    Ok(plan_repos(&PathBuf::from(
        &find_project(&cfg, &project_id)?.path,
    )))
}

#[tauri::command(async)]
pub fn git_snapshot(
    state: State<'_, AppState>,
    registry: State<'_, WorktreeRegistry>,
    cache: State<'_, SnapshotCache>,
    project_id: String,
    repo: String,
) -> Result<RepoSnapshot, String> {
    let cfg = state.snapshot()?;
    let records = registry.for_project(&project_id);
    project_snapshot(&cfg, &records, &project_id, &repo, &cache, now_ms())
}

#[tauri::command(async)]
pub fn git_branch_commits(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
    branch: String,
    base: Option<String>,
) -> Result<Vec<CommitInfo>, String> {
    let base = base.as_deref().map(check_branch).transpose()?;
    let d = dir(&state, &project_id, &repo)?;
    branch_commits(&d, base, check_branch(&branch)?).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn git_branch_diff(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
    branch: String,
    base: String,
) -> Result<DiffStat, String> {
    let d = dir(&state, &project_id, &repo)?;
    diff_stat(&d, check_branch(&base)?, check_branch(&branch)?).map_err(|e| e.to_string())
}

/// Commits of all local branches for the graph, newest first.
#[tauri::command(async)]
pub fn git_graph(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
) -> Result<Vec<GraphCommit>, String> {
    graph_log(&dir(&state, &project_id, &repo)?).map_err(|e| e.to_string())
}

/// Err is a warning to show next to the branches (no `gh`, not logged in, no GitHub remote).
#[tauri::command(async)]
pub fn github_prs(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
) -> Result<Vec<PrInfo>, String> {
    list_prs(&dir(&state, &project_id, &repo)?)
}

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
