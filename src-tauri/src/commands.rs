//! Thin Tauri commands; all logic lives in modules.

use tauri::{AppHandle, State};

use crate::config::{AppConfig, Project};
use crate::launch;
use crate::pty::{SessionInfo, SessionManager};
use crate::state::{check_project, AppState, ProjectCheck};

#[tauri::command]
pub fn config_get(state: State<'_, AppState>) -> Result<AppConfig, String> {
    state.snapshot()
}

#[tauri::command]
pub fn config_save(state: State<'_, AppState>, cfg: AppConfig) -> Result<(), String> {
    state.save_config(cfg)
}

#[tauri::command]
pub fn config_warnings(state: State<'_, AppState>) -> Vec<String> {
    state.warnings.clone()
}

#[tauri::command]
pub fn project_check(path: String) -> ProjectCheck {
    check_project(&path)
}

#[tauri::command]
pub fn project_add(state: State<'_, AppState>, path: String) -> Result<Project, String> {
    state.add_project(&path)
}

#[tauri::command]
pub fn project_update(state: State<'_, AppState>, project: Project) -> Result<(), String> {
    state.update_project(project)
}

#[tauri::command]
pub fn project_remove(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.remove_project(&id)
}

#[tauri::command]
pub fn session_start_manual(
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    project_id: String,
    agent_id: Option<String>,
    prompt: Option<String>,
    cols: u16,
    rows: u16,
) -> Result<SessionInfo, String> {
    let cfg = state.snapshot()?;
    launch::start_manual(
        &cfg,
        &sessions,
        &project_id,
        agent_id.as_deref(),
        prompt,
        cols,
        rows,
    )
}

#[tauri::command]
pub fn session_write(
    sessions: State<'_, SessionManager>,
    id: String,
    data: String,
) -> Result<(), String> {
    sessions.write(&id, &data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn session_resize(
    sessions: State<'_, SessionManager>,
    id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    sessions.resize(&id, cols, rows).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn session_kill(sessions: State<'_, SessionManager>, id: String) -> Result<(), String> {
    sessions.kill(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn sessions_list(sessions: State<'_, SessionManager>) -> Vec<SessionInfo> {
    sessions.list()
}

#[tauri::command]
pub fn session_snapshot(sessions: State<'_, SessionManager>, id: String) -> Option<String> {
    sessions.snapshot(&id)
}

/// `force` = the user already confirmed stopping running sessions.
#[tauri::command]
pub fn app_quit(app: AppHandle, force: bool) {
    crate::tray::request_quit(&app, force);
}

#[tauri::command]
pub fn terminals_window_set(app: AppHandle, detached: bool) -> Result<(), String> {
    crate::windows::set_detached(&app, detached)
}
