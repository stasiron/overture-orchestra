//! Local model: catalog and Ollama state, branch and commit summaries (`summary-updated` events follow requests).

use std::sync::Arc;

use tauri::State;

use super::git::dir;
use crate::config::local_coder::sync_local_coder;
use crate::git::project::check_branch;
use crate::state::AppState;
use crate::summary::catalog::{local_models as read_local_models, LocalModels};
use crate::summary::queue::SummaryQueue;
use crate::summary::request::{
    request, request_commit, CommitSummaryRequest, SummaryKey, SummaryRequest,
};
use crate::summary::SummaryView;

/// Catalog, Ollama version and downloaded models with their roles. Also keeps one agent for each
/// prepared coding model (the UI reloads the config afterwards).
#[tauri::command(async)]
pub fn local_models(state: State<'_, AppState>) -> Result<LocalModels, String> {
    let models = read_local_models(&state.snapshot()?.local_model);
    // Asking Ollama takes a while: read the config again, so changes made meanwhile are not lost.
    let mut cfg = state.snapshot()?;
    if sync_local_coder(&mut cfg, models.listed.then_some(&models.models)) {
        state.save_config(cfg)?;
    }
    Ok(models)
}

/// Current summaries of these branch heads and commits (`branch` ""), in the same order.
#[tauri::command(async)]
pub fn summary_get(
    state: State<'_, AppState>,
    queue: State<'_, Arc<SummaryQueue>>,
    keys: Vec<SummaryKey>,
) -> Result<Vec<SummaryView>, String> {
    keys.iter()
        .map(|k| {
            let d = dir(&state, &k.project_id, &k.repo)?;
            Ok(queue.view(&d.to_string_lossy(), &k.branch, &k.head_sha))
        })
        .collect()
}

/// Queues a summary (nothing when summaries are off); `force` = "Summarize again".
#[tauri::command(async)]
pub fn summary_request(
    state: State<'_, AppState>,
    queue: State<'_, Arc<SummaryQueue>>,
    req: SummaryRequest,
    force: bool,
) -> Result<SummaryView, String> {
    check_branch(&req.branch)?;
    check_branch(&req.base)?;
    let cfg = state.snapshot()?;
    let d = dir(&state, &req.project_id, &req.repo)?;
    request(&queue, &cfg.local_model, &d, &req, force)
}

/// Queues a summary of one commit or merge, before the automatic ones; otherwise like `summary_request`.
#[tauri::command(async)]
pub fn commit_summary_request(
    state: State<'_, AppState>,
    queue: State<'_, Arc<SummaryQueue>>,
    req: CommitSummaryRequest,
    force: bool,
) -> Result<SummaryView, String> {
    let cfg = state.snapshot()?;
    let d = dir(&state, &req.project_id, &req.repo)?;
    request_commit(&queue, &cfg.local_model, &d, &req, force)
}
