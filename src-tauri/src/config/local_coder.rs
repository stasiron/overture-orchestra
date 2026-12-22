//! `local-coder`: the official Claude Code on a local Ollama model, started by `ollama launch claude`.
//!
//! Flags checked on 2026-12-21 in the source of `ollama launch` (ollama v0.40.25, `cmd/launch/launch.go`,
//! `cmd/launch/claude.go`; `ollama --help` could not run: Ollama is not installed on this computer):
//! `ollama launch [INTEGRATION] [-- [EXTRA_ARGS...]]`, `--model/-m <model>`; `ollama launch claude` runs `claude`
//! with `--model <model>` followed by everything after `--`, so 2O's `--settings`, `--session-id`,
//! `--append-system-prompt-file` and the prompt reach Claude Code unchanged.

use super::catalog::strings;
use super::local_model::LocalModelConfig;
use super::model::{AgentProfile, AppConfig, Provider};

pub const LOCAL_CODER_ID: &str = "local-coder";

const USE_FOR: &str = "Claude Code on a local model on this computer's GPU (Ollama). Small, well-scoped steps; slower and weaker than cloud models.";

/// The profile for `code_model`; `None` when no coding model is chosen.
pub fn local_coder(local: &LocalModelConfig) -> Option<AgentProfile> {
    let model = local.code_model.trim();
    if model.is_empty() {
        return None;
    }
    Some(AgentProfile {
        id: LOCAL_CODER_ID.into(),
        label: "Local coder".into(),
        provider: Provider::Claude,
        command: local.command.clone(),
        args: strings(&["launch", "claude", "--model", "{model}", "--", "{prompt}"]),
        instructions_args: Some(strings(&["--append-system-prompt-file", "{file}"])),
        color: "#6B8E7F".into(),
        model: Some(model.into()),
        efforts: vec![],
        default_effort: None,
        use_for: USE_FOR.into(),
        ..Default::default()
    })
}

/// `ollama list` names carry a tag; a name without one means `:latest`.
fn full_name(name: &str) -> String {
    let name = name.trim();
    let last = name.rsplit('/').next().unwrap_or(name);
    if last.contains(':') {
        name.to_string()
    } else {
        format!("{name}:latest")
    }
}

/// Whether `model` is among the downloaded models (`ollama list`).
pub fn is_downloaded(model: &str, downloaded: &[String]) -> bool {
    let want = full_name(model);
    downloaded.iter().any(|d| full_name(d) == want)
}

/// Puts `local-coder` into the agents when the coding model is downloaded, and takes it
/// out otherwise (unless it is the orchestrator). Returns whether the agents changed.
pub fn sync_local_coder(cfg: &mut AppConfig, downloaded: &[String]) -> bool {
    let wanted = local_coder(&cfg.local_model).filter(|p| {
        p.model
            .as_deref()
            .is_some_and(|m| is_downloaded(m, downloaded))
    });
    let pos = cfg.agents.iter().position(|a| a.id == LOCAL_CODER_ID);
    match (pos, wanted) {
        (Some(i), Some(mut p)) => {
            p.enabled = cfg.agents[i].enabled;
            let changed = cfg.agents[i] != p;
            cfg.agents[i] = p;
            changed
        }
        (None, Some(p)) => {
            cfg.agents.push(p);
            true
        }
        (Some(i), None) if cfg.orchestrator.agent_id != LOCAL_CODER_ID => {
            cfg.agents.remove(i);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "local_coder_tests.rs"]
mod tests;
