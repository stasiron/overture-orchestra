//! The robot's questions to the local model and their chat (`<app_local_data_dir>/learning/chat.json`).

use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, State};

use super::learning::dir;
use crate::learning::{self, Chat, ChatEntry, Speaker};
use crate::pty::now_ms;
use crate::state::AppState;
use crate::summary::answer::LocalAnswer;
use crate::summary::buddy::{ask, BuddyRequest};
use crate::summary::queue::SummaryQueue;

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(dir(app)?.join(learning::CHAT_FILE))
}

/// Returns the pending answer; the text comes only in the `local-answer` event.
#[tauri::command(async)]
pub fn buddy_ask(
    state: State<'_, AppState>,
    queue: State<'_, Arc<SummaryQueue>>,
    req: BuddyRequest,
) -> Result<LocalAnswer, String> {
    ask(&queue, &state.snapshot()?, &req)
}

#[tauri::command]
pub fn buddy_chat(app: AppHandle) -> Result<Chat, String> {
    learning::read_chat(&file(&app)?).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn buddy_chat_add(
    app: AppHandle,
    role: Speaker,
    text: String,
    place: Option<String>,
) -> Result<Chat, String> {
    let entry = ChatEntry {
        at_ms: now_ms(),
        role,
        text,
        place,
    };
    learning::add_message(&file(&app)?, entry).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn buddy_chat_clear(app: AppHandle) -> Result<Chat, String> {
    learning::clear_chat(&file(&app)?).map_err(|e| e.to_string())
}
