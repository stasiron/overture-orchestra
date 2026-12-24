//! The `--settings` file a Claude or `agy` session gets: the shared one with 2O's status line
//! (and Claude's hooks), a per-session Claude file with skill/plugin overrides, or an `agy`
//! session's own file that trusts its worktree folder.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::command::CommandSpec;
use crate::config::{AppConfig, Provider, SkillChoice, SkillState};
use crate::pty::SessionInfo;
use crate::skills::plugins::modes_of;
use crate::usage::agy_trust::{self, write_session_settings};
use crate::usage::cli::CLAUDE_SETTINGS_DIR;
use crate::usage::UsagePaths;

fn push_settings(spec: &mut CommandSpec, path: &Path) {
    spec.args.push("--settings".into());
    spec.args.push(path.to_string_lossy().to_string());
}

/// Claude and `agy` sessions in 2O report their state, context and tokens through
/// 2O's status line command (and Claude also through hooks).
pub fn add_status_line(spec: &mut CommandSpec, provider: Option<&Provider>, usage: &UsagePaths) {
    let settings = match provider {
        Some(Provider::Claude) => usage.settings.as_deref(),
        Some(Provider::Antigravity) => usage.agy_settings.as_deref(),
        _ => None,
    };
    if let Some(path) = settings {
        push_settings(spec, path);
    }
}

/// Merges `base_json` (None for Windows Terminal) with Claude skill/plugin overrides.
/// Returns `None` when `skills` produces no Claude settings overrides.
pub fn claude_settings_json(base_json: Option<&str>, skills: &SkillChoice) -> Option<String> {
    let mut plugins = Map::new();
    let mut overrides = Map::new();
    for (id, state) in &skills.states {
        if id.contains('@') {
            plugins.insert(id.clone(), Value::Bool(*state == SkillState::On));
        } else {
            let val = if *state == SkillState::On {
                "on"
            } else {
                "off"
            };
            overrides.insert(id.clone(), Value::String(val.into()));
        }
    }
    let mut env = Map::new();
    for (id, level) in &skills.modes {
        if skills.states.get(id) == Some(&SkillState::Off) {
            continue;
        }
        if let Some(modes) = modes_of(id) {
            env.insert(modes.env.clone(), Value::String(level.clone()));
        }
    }
    if plugins.is_empty() && overrides.is_empty() && env.is_empty() {
        return None;
    }
    let mut v: Value = base_json
        .and_then(|s| serde_json::from_str(s).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    if !plugins.is_empty() {
        v["enabledPlugins"] = Value::Object(plugins);
    }
    if !overrides.is_empty() {
        v["skillOverrides"] = Value::Object(overrides);
    }
    if !env.is_empty() {
        v["env"] = Value::Object(env);
    }
    Some(v.to_string())
}

fn claude_session_file(
    skills: &SkillChoice,
    usage: &UsagePaths,
    external: bool,
    existing_id: &str,
) -> Option<(String, PathBuf)> {
    let base = if external {
        None
    } else {
        usage
            .settings
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
    };
    let json = claude_settings_json(base.as_deref(), skills)?;
    let data = usage.data_dir()?;
    let id = if existing_id.is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        existing_id.to_string()
    };
    let path = write_session_settings(&data.join(CLAUDE_SETTINGS_DIR), &id, &json).ok()?;
    Some((id, path))
}

/// `--settings` for an in-2O session: Claude gets its own file when `meta.skills` has overrides
/// (keeping status line + hooks and taking the file's id), `agy` in trusted 2O worktrees gets its
/// trust file, and otherwise the shared settings file is used.
pub fn add_agent_settings(
    cfg: &AppConfig,
    spec: &mut CommandSpec,
    meta: &mut SessionInfo,
    usage: &UsagePaths,
) {
    let provider = meta.provider.as_ref();
    if provider == Some(&Provider::Claude) {
        if let Some((id, path)) = claude_session_file(&meta.skills, usage, false, &meta.id) {
            push_settings(spec, &path);
            meta.id = id;
            return;
        }
        add_status_line(spec, provider, usage);
        return;
    }
    match agy_trust::session_file(cfg, provider, &meta.project_id, &spec.cwd, usage) {
        Some((id, path)) => {
            push_settings(spec, &path);
            meta.id = id;
        }
        None => add_status_line(spec, provider, usage),
    }
}

/// `--settings` for a Windows Terminal session: Claude overrides only, without 2O's status line
/// or hooks; adds nothing when `meta.skills` has no Claude overrides.
pub fn add_external_settings(spec: &mut CommandSpec, meta: &SessionInfo, usage: &UsagePaths) {
    if meta.provider != Some(Provider::Claude) {
        return;
    }
    if let Some((_, path)) = claude_session_file(&meta.skills, usage, true, "") {
        push_settings(spec, &path);
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
