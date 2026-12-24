use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::defaults::default_config;
use super::model::AppConfig;
use super::validate::validate;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Config file I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Config could not be serialized: {0}")]
    Json(#[from] serde_json::Error),
}

fn unix_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn broken_copy_path(path: &Path) -> PathBuf {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    dir.join(format!("config.broken-{}.json", unix_ts()))
}

/// Missing file → defaults. Unreadable/corrupt file → backup copy + defaults + warning.
/// Validation errors of a parsed file are returned as warnings.
pub fn load(path: &Path) -> (AppConfig, Vec<String>) {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (default_config(), vec![]),
        Err(e) => {
            return (
                default_config(),
                vec![format!("Could not read config, using defaults: {e}")],
            )
        }
    };
    match serde_json::from_str::<AppConfig>(&text) {
        Ok(mut cfg) => {
            // Saved again on the next change; until then the upgrade is redone on load.
            super::migrate::migrate(&mut cfg);
            let mut warnings = validate(&cfg);
            warnings.extend(super::validate::warnings(&cfg));
            (cfg, warnings)
        }
        Err(e) => {
            let backup = broken_copy_path(path);
            let saved = fs::copy(path, &backup).is_ok();
            let mut msg = format!("Config file is corrupted ({e}); using defaults.");
            if saved {
                msg.push_str(&format!(" A copy was saved to {}", backup.display()));
            }
            (default_config(), vec![msg])
        }
    }
}

/// Atomic save: write a temp file in the same directory, then rename over the target.
pub fn save(path: &Path, cfg: &AppConfig) -> Result<(), ConfigError> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir)?;
    let json = serde_json::to_string_pretty(cfg)?;
    let tmp = dir.join(format!(".config.{}.tmp", std::process::id()));
    fs::write(&tmp, json)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::model::Project;

    #[test]
    fn missing_file_gives_defaults_without_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let (cfg, w) = load(&dir.path().join("config.json"));
        assert_eq!(cfg, default_config());
        assert!(w.is_empty());
    }

    #[test]
    fn save_then_load_roundtrip_and_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.json");
        let mut cfg = default_config();
        save(&path, &cfg).unwrap();
        cfg.projects.push(Project {
            id: "p".into(),
            name: "Żółw".into(),
            path: "C:/x".into(),
            color: "#E4572E".into(),
            github_enabled: true,
            trust_agy_worktrees: None,
            hide_ai: false,
            auto_fetch: true,
            learning: true,
        });
        save(&path, &cfg).unwrap();
        let (loaded, w) = load(&path);
        assert_eq!(loaded, cfg);
        assert!(w.is_empty());
        let leftovers: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn corrupted_file_is_backed_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, "{ not json").unwrap();
        let (cfg, w) = load(&path);
        assert_eq!(cfg, default_config());
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("corrupted"));
        let backups: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with("config.broken-") && n.ends_with(".json"))
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            fs::read_to_string(dir.path().join(&backups[0])).unwrap(),
            "{ not json"
        );
    }

    #[test]
    fn invalid_but_parseable_config_returns_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut cfg = default_config();
        cfg.orchestrator.agent_id = "missing".into();
        save(&path, &cfg).unwrap();
        let (_, w) = load(&path);
        assert_eq!(w.len(), 1);
    }
}
