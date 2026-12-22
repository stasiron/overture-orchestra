//! Terminal summaries and the chat with the local model. Both return a pending `LocalAnswer`;
//! the text comes only in the `local-answer` event.

use std::sync::Arc;

use tauri::State;

use crate::git::snapshot::SnapshotCache;
use crate::pty::now_ms;
use crate::state::AppState;
use crate::summary::answer::LocalAnswer;
use crate::summary::chat::{send, ChatRequest};
use crate::summary::chat_context::Sources;
use crate::summary::queue::SummaryQueue;
use crate::summary::terminal::summarize_terminal;
use crate::worktree::WorktreeRegistry;

#[tauri::command(async)]
pub fn terminal_summary(
    state: State<'_, AppState>,
    queue: State<'_, Arc<SummaryQueue>>,
    project_id: String,
    session_id: String,
    title: String,
    text: String,
) -> Result<LocalAnswer, String> {
    let cfg = state.snapshot()?.local_model;
    summarize_terminal(&queue, &cfg, &project_id, &session_id, &title, &text)
}

#[tauri::command(async)]
pub fn chat_send(
    state: State<'_, AppState>,
    queue: State<'_, Arc<SummaryQueue>>,
    registry: State<'_, WorktreeRegistry>,
    cache: State<'_, SnapshotCache>,
    req: ChatRequest,
) -> Result<LocalAnswer, String> {
    let src = Sources {
        cfg: &state.snapshot()?,
        records: &registry.for_project(&req.project_id),
        cache: &cache,
        now_ms: now_ms(),
    };
    send(&queue, &src, &req)
}
