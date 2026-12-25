pub mod app_info;
mod app_setup;
pub mod checks;
pub mod codemap;
pub mod command;
pub mod commands;
pub mod config;
pub mod conversations;
pub mod deploy;
pub mod git;
pub mod hardware;
pub mod history;
pub mod launch;
pub mod learning;
mod modes;
pub mod monitor;
pub mod plan;
pub mod programs;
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

use tauri::{Manager, WindowEvent};

pub use modes::{check_plan_main, signal_main, statusline_main};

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
        .setup(app_setup::setup)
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
            commands::git_remote::git_remote_overview,
            commands::git_remote::git_fetch,
            commands::git_remote::git_file_diff,
            commands::git_work::git_work_status,
            commands::git_work::project_clone_target,
            commands::deploy::deploy_overview,
            commands::history::history_list,
            commands::history::agent_stats,
            commands::history::history_tokens,
            commands::history::history_costs,
            commands::git::github_status,
            commands::git_cleanup::git_cleanup_candidates,
            commands::git_cleanup::git_cleanup_run,
            commands::codemap::codemap_status,
            commands::codemap::codemap_prepare,
            commands::checks::checks_marks,
            commands::checks::checks_mark,
            commands::hardware::hardware_info,
            commands::monitor::usage_sample,
            commands::learning::learning_status,
            commands::learning::learning_progress,
            commands::learning::learning_record,
            commands::learning::learning_set_known,
            commands::learning::learning_reset,
            commands::buddy::buddy_ask,
            commands::buddy::buddy_chat,
            commands::buddy::buddy_chat_add,
            commands::buddy::buddy_chat_clear,
            commands::skills::skills_overview,
            commands::skills::skills_effective,
            commands::skills::step_skills_list,
            commands::skills::step_skills_save,
            commands::summary::local_models,
            commands::summary::summary_get,
            commands::summary::summary_request,
            commands::summary::commit_summary_request,
            commands::local_chat::terminal_summary,
            commands::local_chat::chat_send,
            commands::restore::restore_pending,
            commands::restore::restore_sessions,
            commands::restore::restore_dismiss,
            commands::app_info,
            commands::programs::programs_missing,
            commands::programs::programs_updates,
            commands::programs::plugins_installed,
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
