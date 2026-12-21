//! Summaries already made: `<app_local_data_dir>/summaries.json`, one per `repo|branch|head_sha`,
//! at most `MAX_ENTRIES` (the oldest go first). A new commit changes `head_sha`, so it needs a new summary.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

pub const FILE: &str = "summaries.json";
pub const MAX_ENTRIES: usize = 500;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SummaryEntry {
    /// The repository folder (absolute path).
    pub repo: String,
    pub branch: String,
    pub head_sha: String,
    pub text: String,
    pub model: String,
    pub created_ms: u64,
}

pub fn key(repo: &str, branch: &str, head_sha: &str) -> String {
    format!("{repo}|{branch}|{head_sha}")
}

impl SummaryEntry {
    pub fn key(&self) -> String {
        key(&self.repo, &self.branch, &self.head_sha)
    }
}

pub struct SummaryCache {
    path: PathBuf,
    entries: Mutex<Vec<SummaryEntry>>,
}

impl SummaryCache {
    /// A missing or broken file starts empty.
    pub fn load(path: PathBuf) -> Self {
        let entries = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self {
            path,
            entries: Mutex::new(entries),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<SummaryEntry>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn get(&self, repo: &str, branch: &str, head_sha: &str) -> Option<SummaryEntry> {
        let k = key(repo, branch, head_sha);
        self.lock().iter().find(|e| e.key() == k).cloned()
    }

    /// Replaces the entry with the same key, drops the oldest beyond `MAX_ENTRIES`, saves.
    /// The entry stays in memory even when the file cannot be written.
    pub fn put(&self, entry: SummaryEntry) -> Result<(), String> {
        let mut entries = self.lock();
        let k = entry.key();
        entries.retain(|e| e.key() != k);
        entries.push(entry);
        if entries.len() > MAX_ENTRIES {
            entries.sort_by_key(|e| e.created_ms);
            let extra = entries.len() - MAX_ENTRIES;
            entries.drain(..extra);
        }
        let json = serde_json::to_string(&*entries).map_err(|e| e.to_string())?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&self.path, json).map_err(|e| e.to_string())
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
