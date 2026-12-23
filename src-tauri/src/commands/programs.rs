//! Programs and plugins for Settings → Programs. They start programs or read files, so all are async.

use crate::programs::{installed_plugins, updates, ProgramUpdate};

#[tauri::command(async)]
pub fn programs_missing(names: Vec<String>) -> Vec<String> {
    crate::command::resolve::missing_programs(names)
}

#[tauri::command(async)]
pub fn programs_updates(ids: Vec<String>) -> Result<Vec<ProgramUpdate>, String> {
    updates(&ids)
}

#[tauri::command(async)]
pub fn plugins_installed() -> Vec<String> {
    crate::skills::home_dir()
        .map(|home| installed_plugins(&home))
        .unwrap_or_default()
}
