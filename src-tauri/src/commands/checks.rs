//! Manual-check marks (`<app_local_data_dir>/checks.json`).

use std::collections::HashMap;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::checks::{self, CheckMark};
use crate::pty::now_ms;

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    Ok(dir.join(checks::FILE))
}

#[tauri::command]
pub fn checks_marks(app: AppHandle) -> Result<HashMap<String, CheckMark>, String> {
    Ok(checks::read_all(&file(&app)?))
}

/// `key` = `<plan.id>|<check.id>`; `text` = the check's text at this moment.
#[tauri::command]
pub fn checks_mark(
    app: AppHandle,
    key: String,
    text: String,
    done: bool,
    note: String,
) -> Result<(), String> {
    let value = CheckMark {
        done,
        note,
        text,
        at_ms: now_ms(),
    };
    checks::mark(&file(&app)?, &key, value).map_err(|e| e.to_string())
}
