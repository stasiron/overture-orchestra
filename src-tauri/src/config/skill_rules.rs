//! The human's central choices: which skills and plugins are on, and at which level, per project and model.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::model::AppConfig;
use crate::skills::plugins::modes_of;

/// How closely the orchestrator reviews the merged code when it closes a wave.
pub const REVIEW_LEVELS: [&str; 5] = ["auto", "off", "low", "medium", "high"];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SkillState {
    On,
    Off,
}

/// Keys: a skill's name or a plugin's `<plugin>@<marketplace>`; anything not named stays as it is.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SkillChoice {
    pub states: BTreeMap<String, SkillState>,
    /// Level of a plugin that has levels, e.g. "ultra".
    pub modes: BTreeMap<String, String>,
}

impl SkillChoice {
    pub fn is_empty(&self) -> bool {
        self.states.is_empty() && self.modes.is_empty()
    }

    /// User-facing (English) errors; empty = valid.
    pub fn errors(&self) -> Vec<String> {
        self.modes
            .iter()
            .filter_map(|(id, level)| mode_problem(id, level))
            .collect()
    }
}

/// Why `level` cannot be set for a plugin (with or without `@<marketplace>`); None when it can.
pub fn mode_problem(id: &str, level: &str) -> Option<String> {
    match modes_of(id) {
        None => Some(format!("\"{id}\" has no levels")),
        Some(m) if !m.levels.iter().any(|l| l == level) => Some(format!(
            "\"{id}\" has no level \"{level}\" (use {})",
            m.levels.join(", ")
        )),
        Some(_) => None,
    }
}

/// None = every project / every agent profile (model).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SkillRule {
    pub project_id: Option<String>,
    pub agent_id: Option<String>,
    #[serde(flatten)]
    pub choice: SkillChoice,
}

/// Errors about the rules and the review level. Rules of removed projects and agents are skipped:
/// they never apply, so they must not block saving.
pub(super) fn errors(cfg: &AppConfig) -> Vec<String> {
    let known = |r: &&SkillRule| {
        let project = r.project_id.as_ref();
        let agent = r.agent_id.as_ref();
        project.is_none_or(|id| cfg.projects.iter().any(|p| &p.id == id))
            && agent.is_none_or(|id| cfg.agents.iter().any(|a| &a.id == id))
    };
    let mut errors: Vec<String> = cfg
        .skill_rules
        .iter()
        .filter(known)
        .flat_map(|r| r.choice.errors())
        .map(|e| format!("Skill rule: {e}"))
        .collect();
    let review = cfg.orchestrator.review.as_str();
    if !REVIEW_LEVELS.contains(&review) {
        errors.push(format!(
            "Unknown review level \"{review}\" (use {})",
            REVIEW_LEVELS.join(", ")
        ));
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_config;
    use crate::config::validate::validate;

    fn rule(json: &str) -> SkillRule {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn old_config_without_rules_and_review_loads() {
        let mut v = serde_json::to_value(default_config()).unwrap();
        v.as_object_mut().unwrap().remove("skillRules");
        v["orchestrator"].as_object_mut().unwrap().remove("review");
        let c: AppConfig = serde_json::from_value(v).unwrap();
        assert_eq!(c, default_config());
        assert_eq!(c.orchestrator.review, "auto");
    }

    #[test]
    fn a_rule_is_flat_json_and_every_field_is_optional() {
        let json = r#"{"projectId":null,"agentId":"claude-opus","states":{"teach":"off"},"modes":{"ponytail@ponytail":"ultra"}}"#;
        let r = rule(json);
        assert_eq!(r.choice.states["teach"], SkillState::Off);
        assert_eq!(serde_json::to_string(&r).unwrap(), json);
        assert_eq!(rule("{}"), SkillRule::default());
    }

    #[test]
    fn unknown_levels_are_errors() {
        let mut c = default_config();
        c.skill_rules = vec![rule(r#"{"modes":{"ponytail@ponytail":"ultra"}}"#)];
        assert!(validate(&c).is_empty());
        c.skill_rules = vec![rule(
            r#"{"modes":{"caveman@caveman":"full","ponytail@ponytail":"mega"}}"#,
        )];
        c.orchestrator.review = "max".into();
        assert_eq!(
            validate(&c),
            [
                "Skill rule: \"caveman@caveman\" has no levels",
                "Skill rule: \"ponytail@ponytail\" has no level \"mega\" (use off, lite, full, ultra)",
                "Unknown review level \"max\" (use auto, off, low, medium, high)"
            ]
        );
    }

    #[test]
    fn rules_of_removed_projects_and_agents_are_skipped() {
        let mut c = default_config();
        for scope in [r#""projectId":"gone""#, r#""agentId":"gone""#] {
            c.skill_rules = vec![rule(&format!(r#"{{{scope},"modes":{{"x@y":"z"}}}}"#))];
            assert!(validate(&c).is_empty());
        }
    }
}
