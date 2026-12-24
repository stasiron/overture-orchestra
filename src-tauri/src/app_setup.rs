//! One-time startup wiring: loads stored state and registers it with Tauri.

use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use tauri::{App, Manager};

use crate::{
    conversations, deploy, git, history, monitor, plan, pty, restore, signals, state, summary,
    tauri_sink, tray, usage, worktree,
};

fn usage_paths(data: &Path) -> usage::UsagePaths {
    let prepared = std::env::current_exe()
        .map_err(|e| e.to_string())
        .and_then(|exe| usage::cli::prepare(data, &exe, pty::now_ms()));
    prepared.unwrap_or_else(|_| usage::UsagePaths {
        settings: None,
        agy_settings: None,
        dir: data.join(usage::cli::STATUS_DIR),
    })
}

pub fn setup(app: &mut App) -> Result<(), Box<dyn Error>> {
    let dir = app.path().app_config_dir()?;
    app.manage(state::AppState::load(dir.join("config.json")));
    let data = app.path().app_local_data_dir()?;
    app.manage(conversations::ConversationStore::load(
        data.join("conversations.json"),
    ));
    app.manage(usage_paths(&data));
    // No session survives a restart: their agy trust files go.
    usage::agy_trust::prune(&data.join(usage::agy_trust::DIR), &[]);
    // Per-session Claude settings stay 7 days so Windows Terminal sessions keep working.
    usage::cli::prune_claude_settings(&data.join(usage::cli::CLAUDE_SETTINGS_DIR), pty::now_ms());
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
    app.manage(monitor::Monitor::new());
    let sink = Arc::new(tauri_sink::TauriSink(app.handle().clone()));
    app.manage(summary::open(&data, sink.clone()));
    app.manage(pty::SessionManager::new(sink).with_signals(data.join(signals::DIR)));
    tray::setup(app.handle())?;
    Ok(())
}
