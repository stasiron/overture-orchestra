//! What the person has already seen. StudyFlow will read this file later: keep the format stable.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const LOG_LIMIT: usize = 500;

/// Serializes read-modify-write cycles of the file.
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ConceptProgress {
    pub seen: u32,
    pub last_seen_ms: u64,
    pub known: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub at_ms: u64,
    pub concept_id: String,
    pub event: String,
    pub project_id: Option<String>,
    /// The robot's own words only, never terminal text or prompts.
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Progress {
    pub version: u32,
    pub concepts: BTreeMap<String, ConceptProgress>,
    pub log: Vec<LogEntry>,
}

impl Default for Progress {
    fn default() -> Self {
        Progress {
            version: 1,
            concepts: BTreeMap::new(),
            log: Vec::new(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ProgressError {
    #[error("Cannot access learning progress: {0}")]
    Io(#[from] std::io::Error),
    #[error("Cannot serialize learning progress: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Learning progress lock poisoned")]
    Lock,
}

/// A damaged file is renamed to `progress.bad.json`. A file that cannot be read is an
/// error, so that it is never overwritten with an empty one.
fn load(path: &Path) -> Result<Progress, ProgressError> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Progress::default()),
        Err(e) => return Err(e.into()),
    };
    match serde_json::from_slice::<Progress>(&bytes) {
        Ok(p) if p.version == 1 => Ok(p),
        _ => {
            std::fs::rename(path, path.with_extension("bad.json"))?;
            Ok(Progress::default())
        }
    }
}

fn save(path: &Path, progress: &Progress) -> Result<(), ProgressError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(progress)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn update(path: &Path, f: impl FnOnce(&mut Progress)) -> Result<Progress, ProgressError> {
    let _guard = LOCK.lock().map_err(|_| ProgressError::Lock)?;
    let mut progress = load(path)?;
    f(&mut progress);
    save(path, &progress)?;
    Ok(progress)
}

pub fn read(path: &Path) -> Result<Progress, ProgressError> {
    let _guard = LOCK.lock().map_err(|_| ProgressError::Lock)?;
    load(path)
}

/// Counts one showing of `entry.concept_id` and keeps the newest `LOG_LIMIT` entries.
pub fn record(path: &Path, entry: LogEntry) -> Result<Progress, ProgressError> {
    update(path, |p| {
        let concept = p.concepts.entry(entry.concept_id.clone()).or_default();
        concept.seen = concept.seen.saturating_add(1);
        concept.last_seen_ms = entry.at_ms;
        p.log.push(entry);
        let extra = p.log.len().saturating_sub(LOG_LIMIT);
        p.log.drain(..extra);
    })
}

pub fn set_known(path: &Path, concept_id: &str, known: bool) -> Result<Progress, ProgressError> {
    update(path, |p| {
        p.concepts.entry(concept_id.into()).or_default().known = known;
    })
}

pub fn reset(path: &Path) -> Result<Progress, ProgressError> {
    let _guard = LOCK.lock().map_err(|_| ProgressError::Lock)?;
    let empty = Progress::default();
    save(path, &empty)?;
    Ok(empty)
}
