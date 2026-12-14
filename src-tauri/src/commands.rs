//! Thin Tauri commands; all logic lives in modules.

use tauri::State;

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
