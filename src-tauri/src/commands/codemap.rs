//! The code map of a project. Both read the disk (and git), so they are async.

use std::path::PathBuf;

use tauri::State;

use crate::codemap::{map_status, prepare_viewer, MapStatus, MapViewer};
use crate::git::project::find_project;
use crate::state::AppState;

fn project_dir(state: &AppState, project_id: &str) -> Result<PathBuf, String> {
    let cfg = state.snapshot()?;
    Ok(PathBuf::from(&find_project(&cfg, project_id)?.path))
}

#[tauri::command(async)]
pub fn codemap_status(state: State<'_, AppState>, project_id: String) -> Result<MapStatus, String> {
    Ok(map_status(&project_dir(&state, &project_id)?))
}

#[tauri::command(async)]
pub fn codemap_prepare(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<MapViewer, String> {
    prepare_viewer(&project_dir(&state, &project_id)?)
}
