//! The `--settings` file a Claude or `agy` session in 2O gets: the shared one with 2O's
//! status line (and Claude's hooks), or an `agy` session's own one that trusts its folder.

use crate::command::CommandSpec;
use crate::config::{AppConfig, Provider};
use crate::pty::SessionInfo;
use crate::usage::{agy_trust, UsagePaths};

/// Claude and `agy` sessions in 2O report their state, context and tokens through
/// 2O's status line command (and Claude also through hooks).
pub fn add_status_line(spec: &mut CommandSpec, provider: Option<&Provider>, usage: &UsagePaths) {
    let settings = match provider {
        Some(Provider::Claude) => usage.settings.as_deref(),
        Some(Provider::Antigravity) => usage.agy_settings.as_deref(),
        _ => None,
    };
    if let Some(path) = settings {
        spec.args.push("--settings".into());
        spec.args.push(path.to_string_lossy().to_string());
    }
}

/// `add_status_line` for sessions that may run in a 2O worktree: an `agy` session in the
/// project's step folders, after the human trusted them, gets its own settings file
/// (`usage::agy_trust`) and the session takes that file's id.
pub fn add_agent_settings(
    cfg: &AppConfig,
    spec: &mut CommandSpec,
    meta: &mut SessionInfo,
    usage: &UsagePaths,
) {
    let provider = meta.provider.as_ref();
    match agy_trust::session_file(cfg, provider, &meta.project_id, &spec.cwd, usage) {
        Some((id, path)) => {
            spec.args.push("--settings".into());
            spec.args.push(path.to_string_lossy().to_string());
            meta.id = id;
        }
        None => add_status_line(spec, provider, usage),
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
