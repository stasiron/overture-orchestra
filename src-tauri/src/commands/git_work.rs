//! Working changes and the folder for a clone. Async: git and the disk stay off the UI thread.

use tauri::State;

use super::git::dir;
use crate::config::Project;
use crate::git::clone_target::clone_target;
use crate::git::status::{work_status, WorkStatus};
use crate::state::AppState;

#[tauri::command(async)]
pub fn git_work_status(
    state: State<'_, AppState>,
    project_id: String,
    repo: String,
) -> Result<WorkStatus, String> {
    work_status(&dir(&state, &project_id, &repo)?).map_err(|e| e.to_string())
}

/// Creates an empty folder and adds it as a project; `git clone` then runs in the Git terminal.
#[tauri::command(async)]
pub fn project_clone_target(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<Project, String> {
    clone_target(&parent, &name, |path| state.add_project(path))
}
