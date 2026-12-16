pub mod command;
pub mod commands;
pub mod config;
pub mod launch;
pub mod pty;
pub mod state;
pub mod tauri_sink;

use std::sync::Arc;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            app.manage(state::AppState::load(dir.join("config.json")));
            let sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
            app.manage(pty::SessionManager::new(sink));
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
            commands::session_start_manual,
            commands::session_write,
            commands::session_resize,
            commands::session_kill,
            commands::sessions_list,
            commands::session_snapshot,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            // Agents must not outlive the app as orphaned console processes.
            handle.state::<pty::SessionManager>().kill_all();
        }
    });
}
