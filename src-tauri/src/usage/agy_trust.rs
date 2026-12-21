//! Antigravity trust for 2O's step folders. `agy` asks to trust every new folder and keeps
//! the answer in its own settings by exact path, so each new step worktree asks again.
//! When the human trusted a project's step folders, an `agy` session started in one of the
//! project's 2O worktrees gets its own `--settings` file: the usual status line plus
//! `trustedWorkspaces: [<its folder>]`, for this session only. agy's own files stay untouched.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::UsagePaths;
use crate::config::{AppConfig, Provider};

/// `<app_local_data_dir>/agy-settings/<session_id>.json`.
pub const DIR: &str = "agy-settings";

/// The folder as agy writes it: backslashes on Windows.
fn folder(cwd: &Path) -> String {
    let s = cwd.to_string_lossy().to_string();
    if cfg!(windows) {
        s.replace('/', "\\")
    } else {
        s
    }
}

/// The status line settings 2O already gives agy, plus the session's folder as trusted.
pub fn session_settings_json(status_line_json: &str, cwd: &Path) -> String {
    let mut v: Value = serde_json::from_str(status_line_json)
        .ok()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    v["trustedWorkspaces"] = json!([folder(cwd)]);
    v.to_string()
}

/// A file, not inline JSON: backslashes in inline JSON can break agy's start.
pub fn write_session_settings(
    dir: &Path,
    session_id: &str,
    json: &str,
) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{session_id}.json"));
    std::fs::write(&path, json)?;
    Ok(path)
}

/// Removes the files of sessions that no longer run (at start: all of them).
pub fn prune(dir: &Path, keep_ids: &[String]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string());
        let is_json = path.extension().is_some_and(|x| x == "json");
        if is_json && stem.is_some_and(|s| !keep_ids.contains(&s)) {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn norm(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/").to_lowercase();
    s.trim_end_matches('/').to_string()
}

/// `cwd` lies inside `root` (not `root` itself); Windows paths ignore case and slash style.
pub fn is_inside(cwd: &Path, root: &Path) -> bool {
    let root = norm(root);
    !root.is_empty() && norm(cwd).starts_with(&format!("{root}/"))
}

/// Where 2O creates worktrees: the configured root, else `<data>/worktrees`.
pub fn worktree_root(configured: Option<&str>, data: &Path) -> PathBuf {
    configured.map_or_else(|| data.join("worktrees"), PathBuf::from)
}

/// An Antigravity session in the project's 2O worktrees, after the human said "Trust".
pub fn applies(
    provider: Option<&Provider>,
    trusted: Option<bool>,
    cwd: &Path,
    root: &Path,
) -> bool {
    provider == Some(&Provider::Antigravity) && trusted == Some(true) && is_inside(cwd, root)
}

/// The session's own settings file and the session id it is named after, or `None` when the
/// session keeps the shared `agy-settings.json` (not agy, not trusted, not a 2O worktree,
/// or a file could not be read or written).
pub fn session_file(
    cfg: &AppConfig,
    provider: Option<&Provider>,
    project_id: &str,
    cwd: &Path,
    usage: &UsagePaths,
) -> Option<(String, PathBuf)> {
    let project = cfg.projects.iter().find(|p| p.id == project_id)?;
    // The status folder sits in 2O's data folder (see `cli::prepare`).
    let data = usage.dir.parent()?;
    let root = worktree_root(cfg.worktree_root.as_deref(), data).join(&project.id);
    if !applies(provider, project.trust_agy_worktrees, cwd, &root) {
        return None;
    }
    let status = std::fs::read_to_string(usage.agy_settings.as_ref()?).ok()?;
    let id = uuid::Uuid::new_v4().to_string();
    let json = session_settings_json(&status, cwd);
    let path = write_session_settings(&data.join(DIR), &id, &json).ok()?;
    Some((id, path))
}

#[cfg(test)]
#[path = "agy_trust_tests.rs"]
pub(crate) mod tests;
