//! Thin `#[tauri::command]` wrappers; all logic lives in modules.

pub mod checks;
pub mod codemap;
pub mod deploy;
pub mod git;
pub mod git_cleanup;
pub mod git_fix;
pub mod git_remote;
pub mod git_work;
pub mod hardware;
pub mod history;
pub mod local_chat;
pub mod plans;
pub mod restore;
pub mod sessions;
pub mod skills;
pub mod summary;

use tauri::{AppHandle, State};

use crate::app_info::AppInfo;
use crate::config::{AppConfig, Project};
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
pub fn app_info() -> Result<AppInfo, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(crate::app_info::app_info(&exe))
}

#[tauri::command(async)]
pub fn programs_missing(names: Vec<String>) -> Vec<String> {
    crate::command::resolve::missing_programs(names)
}

#[tauri::command]
pub fn ponytail_installed() -> bool {
    crate::skills::home_dir().is_some_and(|h| crate::usage::ponytail::installed(&h))
}

/// `force` = the user already confirmed stopping running sessions.
#[tauri::command]
pub fn app_quit(app: AppHandle, force: bool) {
    crate::tray::request_quit(&app, force);
}
