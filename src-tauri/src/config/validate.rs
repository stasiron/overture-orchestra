use std::collections::HashSet;

use super::model::AppConfig;
use super::validate_agents::{orchestrator_warnings, validate_agents};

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

pub(super) fn duplicates<'a>(ids: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut seen = HashSet::new();
    let mut dups = Vec::new();
    for id in ids {
        if !seen.insert(id) && !dups.contains(&id) {
            dups.push(id);
        }
    }
    dups
}

/// Returns user-facing (English) errors; empty = valid.
pub fn validate(cfg: &AppConfig) -> Vec<String> {
    let mut errors = Vec::new();

    for id in duplicates(cfg.projects.iter().map(|p| p.id.as_str())) {
        errors.push(format!("Duplicate project id: {id}"));
    }
    for p in &cfg.projects {
        if !is_hex_color(&p.color) {
            errors.push(format!(
                "Project \"{}\" has an invalid color: {}",
                p.name, p.color
            ));
        }
    }
    validate_agents(cfg, &mut errors);
    errors.extend(super::skill_rules::errors(cfg));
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
    let mut w = orchestrator_warnings(cfg);
    w.extend(cfg.local_model.warnings());
    w.extend(cfg.ui.warnings());
    w
}

#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;
