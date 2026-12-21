//! Checks of the agent profiles and of the orchestrator's choice among them.

use super::model::{AgentProfile, AppConfig};
use super::validate::{duplicates, is_hex_color, is_kebab_case};

/// `{model}` needs a model; `{effort}` needs levels and a default; the default must be a level.
fn effort_errors(a: &AgentProfile, errors: &mut Vec<String>) {
    let uses = |key: &str| a.args.iter().any(|x| x.contains(key));
    if uses("{model}") && a.model.as_deref().is_none_or(|m| m.trim().is_empty()) {
        errors.push(format!(
            "Agent \"{}\" uses {{model}} but has no model",
            a.id
        ));
    }
    if uses("{effort}") && (a.efforts.is_empty() || a.default_effort.is_none()) {
        errors.push(format!(
            "Agent \"{}\" uses {{effort}} but has no levels or default level",
            a.id
        ));
    }
    if let Some(d) = &a.default_effort {
        if !a.efforts.contains(d) {
            errors.push(format!(
                "Agent \"{}\" default level \"{d}\" is not one of its levels",
                a.id
            ));
        }
    }
    if !a.efforts.is_empty() && a.active_efforts().is_empty() {
        errors.push(format!(
            "Agent \"{}\" must have at least one level turned on",
            a.id
        ));
    }
}

fn orchestrator(cfg: &AppConfig) -> Option<&AgentProfile> {
    cfg.agents
        .iter()
        .find(|a| a.id == cfg.orchestrator.agent_id)
}

/// Appends the errors about agents and the orchestrator.
pub(super) fn validate_agents(cfg: &AppConfig, errors: &mut Vec<String>) {
    for id in duplicates(cfg.agents.iter().map(|a| a.id.as_str())) {
        errors.push(format!("Duplicate agent id: {id}"));
    }
    for a in &cfg.agents {
        if !is_kebab_case(&a.id) {
            errors.push(format!("Agent id must be kebab-case: {}", a.id));
        }
        if !is_hex_color(&a.color) {
            errors.push(format!(
                "Agent \"{}\" has an invalid color: {}",
                a.id, a.color
            ));
        }
        if !a.args.iter().any(|arg| arg.contains("{prompt}")) {
            errors.push(format!("Agent \"{}\" args must contain {{prompt}}", a.id));
        }
        effort_errors(a, errors);
    }
    match orchestrator(cfg) {
        Some(a) => {
            if let Some(e) = &cfg.orchestrator.effort {
                if !a.efforts.contains(e) {
                    errors.push(format!(
                        "Orchestrator effort \"{e}\" is not a level of {}",
                        a.id
                    ));
                }
            }
        }
        None => errors.push(format!(
            "Orchestrator agent does not exist: {}",
            cfg.orchestrator.agent_id
        )),
    }
    if cfg.enabled_agents().next().is_none() {
        let providers_off = cfg
            .agents
            .iter()
            .all(|a| !cfg.provider_enabled(&a.provider));
        let what = if providers_off { "provider" } else { "agent" };
        errors.push(format!("At least one {what} must stay turned on"));
    }
}

/// The orchestrator is set to something switched off (the config still saves).
pub(super) fn orchestrator_warnings(cfg: &AppConfig) -> Vec<String> {
    let Some(a) = orchestrator(cfg) else {
        return vec![];
    };
    if !cfg.provider_enabled(&a.provider) {
        return vec![format!(
            "Orchestrator agent \"{}\" belongs to a provider that is turned off",
            a.id
        )];
    }
    let mut w = Vec::new();
    if !a.enabled {
        w.push(format!(
            "Agent \"{}\" is turned off in Settings → Agents",
            a.label
        ));
    }
    if let Some(e) = &cfg.orchestrator.effort {
        if a.disabled_efforts.contains(e) {
            w.push(format!(
                "Level \"{e}\" of {} is turned off in Settings → Agents",
                a.label
            ));
        }
    }
    w
}
