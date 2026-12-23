//! `local-…` agents: the official Claude Code on a local Ollama model, started by `ollama launch claude`.
//!
//! Flags checked on 2026-12-21 in the source of `ollama launch` (ollama v0.40.25, `cmd/launch/launch.go`,
//! `cmd/launch/claude.go`; `ollama --help` could not run: Ollama is not installed on this computer):
//! `ollama launch [INTEGRATION] [-- [EXTRA_ARGS...]]`, `--model/-m <model>`; `ollama launch claude` runs `claude`
//! with `--model <model>` followed by everything after `--`, so 2O's `--settings`, `--session-id`,
//! `--append-system-prompt-file` and the prompt reach Claude Code unchanged.

use super::catalog::strings;
use super::local_model::ModelRole;
use super::model::{AgentProfile, AppConfig, Provider};
use super::model_names::{full_name, variant_base};
use crate::summary::catalog::InstalledModel;

/// The single agent of 2O up to 0.10.0.
const OLD_ID: &str = "local-coder";

const USE_FOR: &str = "Claude Code on a local model on this computer's GPU (Ollama). Small, well-scoped steps; slower and weaker than cloud models.";

fn local_coder(id: String, command: &str, m: &InstalledModel) -> AgentProfile {
    AgentProfile {
        id,
        label: m.name.clone(),
        provider: Provider::Claude,
        command: command.into(),
        args: strings(&["launch", "claude", "--model", "{model}", "--", "{prompt}"]),
        instructions_args: Some(strings(&["--append-system-prompt-file", "{file}"])),
        color: "#6B8E7F".into(),
        model: Some(m.variant.clone()),
        efforts: vec![],
        default_effort: None,
        use_for: USE_FOR.into(),
        ..Default::default()
    }
}

/// `qwen2.5-coder:14b` → `local-qwen2-5-coder-14b`.
fn id_for(model: &str) -> String {
    let lower = model.to_lowercase();
    let words = lower.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
    format!("local-{}", words.join("-"))
}

/// Made by 2O, not added by hand.
fn is_own(a: &AgentProfile) -> bool {
    a.id.starts_with("local-") && a.args.starts_with(&strings(&["launch", "claude"]))
}

/// Whether the agent runs `model` or 2O's copy of it.
fn runs(a: &AgentProfile, model: &str) -> bool {
    let own = a.model.as_deref().unwrap_or_default();
    full_name(variant_base(own).unwrap_or(own)) == model
}

/// `id`, or `id-2`, `id-3`… when it is taken.
fn free_id(cfg: &AppConfig, id: String) -> String {
    let free = |id: &String| cfg.agents.iter().all(|a| a.id != *id);
    let numbered = (2..).map(|n| format!("{id}-{n}"));
    std::iter::once(id.clone())
        .chain(numbered)
        .find(free)
        .unwrap_or(id)
}

/// Keeps one agent for each coding model whose copy with the chosen context is ready, and takes out the
/// others (not the orchestrator). `None` = Ollama did not answer: nothing changes. Returns whether the
/// agents changed.
pub fn sync_local_coder(cfg: &mut AppConfig, models: Option<&Vec<InstalledModel>>) -> bool {
    let Some(models) = models else {
        return false;
    };
    let before = cfg.agents.clone();
    let mut keep = vec![cfg.orchestrator.agent_id.clone()];
    for m in models {
        let same = |a: &&AgentProfile| is_own(a) && runs(a, &m.name);
        let enabled = before.iter().find(same).is_none_or(|a| a.enabled);
        let pos = cfg.agents.iter().position(|a| a.id != OLD_ID && same(&a));
        if let (false, Some(i)) = (m.described, pos) {
            keep.push(cfg.agents[i].id.clone());
        }
        if m.role != ModelRole::Coding || !m.variant_ready {
            continue;
        }
        let id = match pos {
            Some(i) => cfg.agents[i].id.clone(),
            None => free_id(cfg, id_for(&m.name)),
        };
        keep.push(id.clone());
        let mut profile = local_coder(id, &cfg.local_model.command, m);
        profile.enabled = enabled;
        match pos {
            Some(i) => cfg.agents[i] = profile,
            None => cfg.agents.push(profile),
        }
    }
    cfg.agents.retain(|a| !is_own(a) || keep.contains(&a.id));
    if cfg.enabled_agents().next().is_none() {
        // Such a config cannot be saved; keep the old agent until a new one is ready.
        cfg.agents = before;
        return false;
    }
    cfg.agents != before
}

#[cfg(test)]
#[path = "local_coder_tests.rs"]
mod tests;
