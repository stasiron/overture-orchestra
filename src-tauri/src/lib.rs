pub mod command;
pub mod commands;
pub mod config;
pub mod conversations;
pub mod launch;
pub mod pty;
pub mod state;
pub mod tauri_sink;
pub mod tray;
pub mod windows;

use std::sync::Arc;

use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            app.manage(state::AppState::load(dir.join("config.json")));
            let sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
            app.manage(pty::SessionManager::new(sink));
            tray::setup(app.handle())?;
            windows::restore(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if window.label() == windows::TERMINALS {
                    windows::on_closed(app);
                } else if window.label() == "main" && close_to_tray(app) {
                    // Agents keep working; the tray icon brings the window back.
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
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
            commands::app_quit,
            commands::terminals_window_set,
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

fn close_to_tray(app: &tauri::AppHandle) -> bool {
    app.state::<state::AppState>()
        .snapshot()
        .map(|c| c.ui.close_to_tray)
        .unwrap_or(true)
}
