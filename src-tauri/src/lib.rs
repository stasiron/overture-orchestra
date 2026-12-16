pub mod command;
pub mod commands;
pub mod config;
pub mod pty;
pub mod state;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            app.manage(state::AppState::load(dir.join("config.json")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::config_get,
            commands::config_save,
            commands::config_warnings,
            commands::project_check,
            commands::project_add,
            commands::project_update,
            commands::project_remove,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
