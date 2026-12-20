use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const FILE: &str = "checks.json";

/// Serializes read-modify-write cycles of the file.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CheckMark {
    pub done: bool,
    pub note: String,
    /// Text of the check at the moment it was marked; a changed text invalidates the mark.
    pub text: String,
    pub at_ms: u64,
}

#[derive(Debug, Error)]
pub enum CheckError {
    #[error("cannot write checks: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot serialize checks: {0}")]
    Json(#[from] serde_json::Error),
    #[error("checks lock poisoned")]
    Lock,
}

/// Missing or corrupted file = empty map. Keys are `<plan.id>|<check.id>`.
pub fn read_all(path: &Path) -> HashMap<String, CheckMark> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Stores one mark, replacing any earlier mark under the same key (atomic write).
pub fn mark(path: &Path, key: &str, value: CheckMark) -> Result<(), CheckError> {
    let _guard = WRITE_LOCK.lock().map_err(|_| CheckError::Lock)?;
    let mut all = read_all(path);
    all.insert(key.to_string(), value);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&all)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}
