pub mod command;
pub mod commands;
pub mod config;
pub mod conversations;
pub mod deploy;
pub mod git;
pub mod history;
pub mod launch;
pub mod plan;
pub mod pty;
pub mod skills;
pub mod state;
pub mod tauri_sink;
pub mod tray;
pub mod usage;
pub mod worktree;

use std::sync::Arc;

use tauri::{Manager, WindowEvent};

/// Runs the status line mode (see `usage::cli`) when 2O was started for it.
pub fn statusline_main() -> bool {
    let args: Vec<String> = std::env::args().collect();
    let session = std::env::var(pty::SESSION_ENV).ok();
    usage::cli::run(
        &args,
        session,
        &mut std::io::stdin(),
        &mut std::io::stdout(),
        pty::now_ms(),
    )
}

/// `--check-plan` mode (see `plan::check_cli`); Some(exit code) when it ran.
pub fn check_plan_main() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    plan::check_cli::run(&args, &mut std::io::stdout())
}

fn usage_paths(data: &std::path::Path) -> usage::UsagePaths {
    let prepared = std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|exe| usage::cli::prepare(data, &exe, pty::now_ms()));
    match prepared {
        Ok((settings, dir)) => usage::UsagePaths {
            settings: Some(settings),
            dir,
        },
        Err(_) => usage::UsagePaths {
            settings: None,
            dir: data.join(usage::cli::STATUS_DIR),
        },
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // First plugin: a second start (e.g. the desktop shortcut while 2O sits in the tray)
        // shows this window and exits instead of adding a second tray icon.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            app.manage(state::AppState::load(dir.join("config.json")));
            let data = app.path().app_local_data_dir()?;
            app.manage(conversations::ConversationStore::load(
                data.join("conversations.json"),
            ));
            app.manage(usage_paths(&data));
            app.manage(worktree::WorktreeRegistry::load(
                data.join("worktrees.json"),
            ));
            let plan_sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
            app.manage(plan::PlanWatcher::new(plan_sink));
            app.manage(git::snapshot::SnapshotCache::default());
            app.manage(deploy::load::DeployCache::default());
            let sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
            app.manage(pty::SessionManager::new(sink));
            tray::setup(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && close_to_tray(window.app_handle()) {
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
            commands::sessions::session_start,
            commands::sessions::session_pop_out,
            commands::sessions::conversations_recent,
            commands::sessions::sessions_usage,
            commands::sessions::agy_usage,
            commands::plans::plans_list,
            commands::plans::orchestrator_start,
            commands::plans::task_start,
            commands::plans::provider_usage,
            commands::sessions::session_write,
            commands::sessions::session_resize,
            commands::sessions::session_kill,
            commands::sessions::sessions_list,
            commands::sessions::session_snapshot,
            commands::git::git_repos,
            commands::git::git_snapshot,
            commands::git::git_branch_commits,
            commands::git::git_branch_diff,
            commands::git::github_prs,
            commands::git::git_graph,
            commands::git::git_branch_merged,
            commands::git_fix::git_fix_start,
            commands::deploy::deploy_overview,
            commands::git::github_status,
            commands::git_cleanup::git_cleanup_candidates,
            commands::git_cleanup::git_cleanup_run,
            commands::app_quit,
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
