//! One JSON file per 2O session in the status folder, written by the status line command.

use std::path::{Path, PathBuf};

use super::{ponytail::level_from_prompt, UsageReport};

/// Reports older than this are deleted when 2O starts.
pub const KEEP_MS: u64 = 7 * 24 * 3600 * 1000;

fn file(dir: &Path, session_id: &str) -> Option<PathBuf> {
    let safe = !session_id.is_empty()
        && session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');
    safe.then(|| dir.join(format!("{session_id}.json")))
}

pub fn write(dir: &Path, r: &UsageReport) -> Result<(), String> {
    let path = file(dir, &r.session_id).ok_or("Bad session id")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string(r).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

pub fn read(dir: &Path, session_id: &str) -> Option<UsageReport> {
    let text = std::fs::read_to_string(file(dir, session_id)?).ok()?;
    serde_json::from_str(&text).ok()
}

/// The human sent a prompt: what the session costs from now on belongs to it.
pub fn start_turn(dir: &Path, session_id: &str, prompt: &str) {
    if let Some(mut r) = read(dir, session_id) {
        r.turn_start_usd = r.cost_usd;
        if let Some(level) = level_from_prompt(prompt) {
            r.ponytail = Some(level.into());
        }
        // A failed write only means the card counts this prompt together with the last one.
        let _ = write(dir, &r);
    }
}

/// A new conversation in the session (`/clear`): ponytail is back at its default level.
pub fn forget_ponytail(dir: &Path, session_id: &str) {
    if let Some(mut r) = read(dir, session_id) {
        r.ponytail = None;
        // A failed write only means the card shows the old level.
        let _ = write(dir, &r);
    }
}

pub fn read_all(dir: &Path) -> Vec<UsageReport> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return vec![];
    };
    entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect()
}

/// Deletes reports older than `KEEP_MS`.
pub fn prune(dir: &Path, now_ms: u64) {
    for r in read_all(dir) {
        if now_ms.saturating_sub(r.at_ms) > KEEP_MS {
            if let Some(p) = file(dir, &r.session_id) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(id: &str, at: u64) -> UsageReport {
        UsageReport {
            session_id: id.into(),
            context_used_pct: Some(10.0),
            at_ms: at,
            ..Default::default()
        }
    }

    #[test]
    fn write_read_and_prune() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().join("status");
        write(&d, &report("a-1", 1)).unwrap();
        write(&d, &report("b-2", KEEP_MS + 10)).unwrap();
        assert_eq!(read(&d, "a-1").unwrap().at_ms, 1);
        assert_eq!(read_all(&d).len(), 2);
        prune(&d, KEEP_MS + 20);
        assert!(read(&d, "a-1").is_none());
        assert_eq!(read_all(&d).len(), 1);
    }

    #[test]
    fn rejects_ids_that_are_not_file_names() {
        let dir = tempfile::tempdir().unwrap();
        assert!(write(dir.path(), &report("../x", 1)).is_err());
        assert!(read(dir.path(), "").is_none());
        assert!(read_all(&dir.path().join("missing")).is_empty());
    }
}
