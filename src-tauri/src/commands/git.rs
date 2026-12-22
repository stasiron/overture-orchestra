//! Git tab commands. They run git, so they run off the UI thread (`async`).

use std::path::PathBuf;

use tauri::State;

use crate::git::commits::{branch_commits, diff_stat, DiffStat};
use crate::git::github::{list_prs, PrInfo};
use crate::git::github_status::{github_status as read_status, GitHubStatus};
use crate::git::graph::{graph_log, GraphCommit};
use crate::git::merged::{merged_info, MergedInfo};
use crate::git::project::{check_branch, find_project, project_snapshot, repo_path};
use crate::git::snapshot::{RepoSnapshot, SnapshotCache};
use crate::git::CommitInfo;
use crate::plan::repos::plan_repos;
use crate::pty::now_ms;
use crate::state::AppState;
use crate::worktree::WorktreeRegistry;

pub(super) fn dir(state: &AppState, project_id: &str, repo: &str) -> Result<PathBuf, String> {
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

/// For a merged branch: the commit on its base that brought it in, and its commits.
#[tauri::command(async)]
pub fn git_branch_merged(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
    branch: String,
    base: String,
) -> Result<MergedInfo, String> {
    let d = dir(&state, &project_id, &repo)?;
    merged_info(&d, check_branch(&base)?, check_branch(&branch)?).map_err(|e| e.to_string())
}

/// Commits of all local branches for the graph, newest first; with `include_remote` the server's too.
#[tauri::command(async)]
pub fn git_graph(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
    include_remote: Option<bool>,
) -> Result<Vec<GraphCommit>, String> {
    let d = dir(&state, &project_id, &repo)?;
    graph_log(&d, include_remote.unwrap_or(false)).map_err(|e| e.to_string())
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

/// Whether the repository has a GitHub remote and `gh` is signed in (`off` when the project disables GitHub).
#[tauri::command(async)]
pub fn github_status(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
) -> Result<GitHubStatus, String> {
    let cfg = state.snapshot()?;
    let project = find_project(&cfg, &project_id)?;
    Ok(read_status(
        &repo_path(project, &repo)?,
        project.github_enabled,
    ))
}
