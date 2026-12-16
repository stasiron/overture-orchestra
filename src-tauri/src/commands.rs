//! Thin Tauri commands; all logic lives in modules.

use tauri::{AppHandle, State};

use crate::config::{AppConfig, Project};
use crate::conversations::{ConversationStore, RecentConversation};
use crate::launch::{self, StartRequest};
use crate::pty::{SessionInfo, SessionManager};
use crate::state::{check_project, AppState, ProjectCheck};
use crate::usage::{self, UsagePaths, UsageReport};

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
pub fn session_start(
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    convs: State<'_, ConversationStore>,
    usage: State<'_, UsagePaths>,
    req: StartRequest,
) -> Result<Option<SessionInfo>, String> {
    launch::start(&state.snapshot()?, &sessions, &convs, &usage, &req)
}

#[tauri::command]
pub fn session_pop_out(
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    id: String,
) -> Result<(), String> {
    launch::pop_out(&state.snapshot()?, &sessions, &usage, &id)
}

/// Antigravity plan limits (`agy usage --json`), run off the main thread.
#[tauri::command]
pub async fn agy_usage() -> Result<usage::agy::AgyUsage, String> {
    tauri::async_runtime::spawn_blocking(|| usage::agy::fetch(crate::pty::now_ms()))
        .await
        .map_err(|e| e.to_string())?
}

/// Latest context and limit reports of Claude sessions (see `usage`).
#[tauri::command]
pub fn sessions_usage(usage: State<'_, UsagePaths>) -> Vec<UsageReport> {
    usage::store::read_all(&usage.dir)
}

#[tauri::command]
pub fn conversations_recent(
    convs: State<'_, ConversationStore>,
    project_id: String,
) -> Vec<RecentConversation> {
    convs.recent(&project_id)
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
