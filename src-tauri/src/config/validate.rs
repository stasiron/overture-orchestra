use std::collections::HashSet;

use super::model::{AgentProfile, AppConfig};

pub fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

pub fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

fn duplicates<'a>(ids: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut seen = HashSet::new();
    let mut dups = Vec::new();
    for id in ids {
        if !seen.insert(id) && !dups.contains(&id) {
            dups.push(id);
        }
    }
    dups
}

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
}

/// Returns user-facing (English) errors; empty = valid.
pub fn validate(cfg: &AppConfig) -> Vec<String> {
    let mut errors = Vec::new();

    for id in duplicates(cfg.projects.iter().map(|p| p.id.as_str())) {
        errors.push(format!("Duplicate project id: {id}"));
    }
    for id in duplicates(cfg.agents.iter().map(|a| a.id.as_str())) {
        errors.push(format!("Duplicate agent id: {id}"));
    }
    for p in &cfg.projects {
        if !is_hex_color(&p.color) {
            errors.push(format!(
                "Project \"{}\" has an invalid color: {}",
                p.name, p.color
            ));
        }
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
        effort_errors(a, &mut errors);
    }
    let orch = cfg
        .agents
        .iter()
        .find(|a| a.id == cfg.orchestrator.agent_id);
    if let (Some(a), Some(e)) = (orch, &cfg.orchestrator.effort) {
        if !a.efforts.contains(e) {
            errors.push(format!(
                "Orchestrator effort \"{e}\" is not a level of {}",
                a.id
            ));
        }
    }
    if !cfg.agents.iter().any(|a| a.id == cfg.orchestrator.agent_id) {
        errors.push(format!(
            "Orchestrator agent does not exist: {}",
            cfg.orchestrator.agent_id
        ));
    }
    if cfg.enabled_agents().next().is_none() {
        errors.push("At least one provider must stay turned on".to_string());
    }
    let l = &cfg.parallel_limits;
    for (name, v) in [
        ("claude", l.claude),
        ("antigravity", l.antigravity),
        ("codex", l.codex),
        ("custom", l.custom),
    ] {
        if !(1..=20).contains(&v) {
            errors.push(format!(
                "Parallel limit for {name} must be between 1 and 20, got {v}"
            ));
        }
    }
    errors
}

/// Non-blocking problems (the config still saves).
pub fn warnings(cfg: &AppConfig) -> Vec<String> {
    let orch = cfg
        .agents
        .iter()
        .find(|a| a.id == cfg.orchestrator.agent_id);
    let mut w = match orch {
        Some(a) if !cfg.provider_enabled(&a.provider) => vec![format!(
            "Orchestrator agent \"{}\" belongs to a provider that is turned off",
            a.id
        )],
        _ => vec![],
    };
    w.extend(cfg.local_model.warnings());
    w.extend(cfg.ui.warnings());
    w
}

#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;
