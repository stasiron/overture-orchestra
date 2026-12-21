pub mod checks;
pub mod command;
pub mod commands;
pub mod config;
pub mod conversations;
pub mod deploy;
pub mod git;
pub mod hardware;
pub mod history;
pub mod launch;
mod modes;
pub mod plan;
pub mod pty;
pub mod restore;
pub mod signals;
pub mod skills;
pub mod state;
pub mod summary;
pub mod tauri_sink;
pub mod tray;
pub mod usage;
pub mod worktree;

use std::sync::Arc;

use tauri::{Manager, WindowEvent};

pub use modes::{check_plan_main, signal_main, statusline_main};

fn usage_paths(data: &std::path::Path) -> usage::UsagePaths {
    let prepared = std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|exe| usage::cli::prepare(data, &exe, pty::now_ms()));
    prepared.unwrap_or_else(|_| usage::UsagePaths {
        settings: None,
        agy_settings: None,
        dir: data.join(usage::cli::STATUS_DIR),
    })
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
            // No session survives a restart: their agy trust files go.
            usage::agy_trust::prune(&data.join(usage::agy_trust::DIR), &[]);
            app.manage(history::History::open(data.join("history"), pty::now_ms()));
            app.manage(worktree::WorktreeRegistry::load(
                data.join("worktrees.json"),
            ));
            let plan_sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
            app.manage(plan::PlanWatcher::new(plan_sink));
            let journal = restore::Journal::open(data.join(restore::FILE));
            app.manage(restore::Pending::new(journal.take()));
            app.manage(journal);
            app.manage(git::snapshot::SnapshotCache::default());
            app.manage(deploy::load::DeployCache::default());
            let sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
            app.manage(summary::open(&data, sink.clone()));
            app.manage(pty::SessionManager::new(sink).with_signals(data.join(signals::DIR)));
            tray::setup(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && tray::close_to_tray(window.app_handle()) {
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
            commands::plans::step_conversation_continue,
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
            commands::history::history_list,
            commands::history::agent_stats,
            commands::history::history_tokens,
            commands::git::github_status,
            commands::git_cleanup::git_cleanup_candidates,
            commands::git_cleanup::git_cleanup_run,
            commands::checks::checks_marks,
            commands::checks::checks_mark,
            commands::hardware::hardware_info,
            commands::summary::local_models,
            commands::summary::summary_get,
            commands::summary::summary_request,
            commands::restore::restore_pending,
            commands::restore::restore_sessions,
            commands::restore::restore_dismiss,
            commands::app_quit,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            // Agents must not outlive the app as orphaned console processes. The journal
            // keeps them (e.g. Windows shutting down) so they can be reopened next time.
            let _ = handle.state::<restore::Journal>().freeze();
            handle.state::<pty::SessionManager>().kill_all();
        }
    });
}
