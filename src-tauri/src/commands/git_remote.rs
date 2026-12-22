//! Server branches for the Git tab. They run git, so they run off the UI thread (`async`).

use tauri::State;

use super::git::dir;
use crate::git::fetch::fetch;
use crate::git::file_diff::{file_diff, FileDiff};
use crate::git::project::check_branch;
use crate::git::remote::{remote_overview, RemoteOverview};
use crate::state::AppState;

#[tauri::command(async)]
pub fn git_remote_overview(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
) -> Result<RemoteOverview, String> {
    remote_overview(&dir(&state, &project_id, &repo)?).map_err(|e| e.to_string())
}

/// Updates `refs/remotes` only; never asks for a password.
#[tauri::command(async)]
pub fn git_fetch(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
) -> Result<(), String> {
    fetch(&dir(&state, &project_id, &repo)?).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn git_file_diff(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
    branch: String,
    base: String,
    path: String,
) -> Result<FileDiff, String> {
    let d = dir(&state, &project_id, &repo)?;
    file_diff(&d, check_branch(&base)?, check_branch(&branch)?, &path).map_err(|e| e.to_string())
}
