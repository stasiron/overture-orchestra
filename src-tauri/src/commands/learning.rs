//! Educational mode: pack status and progress (`<app_local_data_dir>/learning/`).

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::learning::{self, LearningStatus, LogEntry, Progress};
use crate::pty::now_ms;

pub(super) fn dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    Ok(dir.join(learning::DIR))
}

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(dir(app)?.join(learning::PROGRESS_FILE))
}

/// Reads up to 5 MB, so off the UI thread.
#[tauri::command(async)]
pub fn learning_status(app: AppHandle) -> Result<LearningStatus, String> {
    Ok(learning::status(&dir(&app)?))
}

#[tauri::command]
pub fn learning_progress(app: AppHandle) -> Result<Progress, String> {
    learning::read(&file(&app)?).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn learning_record(
    app: AppHandle,
    concept_id: String,
    event: String,
    project_id: Option<String>,
    text: String,
) -> Result<Progress, String> {
    let entry = LogEntry {
        at_ms: now_ms(),
        concept_id,
        event,
        project_id,
        text,
    };
    learning::record(&file(&app)?, entry).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn learning_set_known(
    app: AppHandle,
    concept_id: String,
    known: bool,
) -> Result<Progress, String> {
    learning::set_known(&file(&app)?, &concept_id, known).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn learning_reset(app: AppHandle) -> Result<Progress, String> {
    learning::reset(&file(&app)?).map_err(|e| e.to_string())
}
