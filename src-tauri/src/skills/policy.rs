//! Which source decides about a skill. Weakest to strongest: the agent's own settings, the human's rules
//! (all projects, model, project, project and model), the plan, the human's choice on the board.

use std::collections::BTreeMap;

use serde::Serialize;

use super::inventory::{Entry, Kind};
use super::plugins::{default_state_of, plugin_name};
use crate::config::{SkillChoice, SkillRule, SkillState};

/// Ordered from the weakest.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    /// 2O sets nothing: the user's own setting in the agent program stays.
    Default,
    All,
    Model,
    Project,
    ProjectModel,
    Plan,
    Board,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    /// None = 2O sets nothing.
    pub state: Option<SkillState>,
    /// None = 2O sets nothing, or the plugin is off.
    pub level: Option<String>,
    pub source: Source,
}

pub type Layer = (Source, SkillChoice);

/// Built-in default states from `agent-plugins.json` (weakest layer, e.g. `understand-anything` = off).
pub fn builtin_choice(entries: &[Entry]) -> SkillChoice {
    let mut choice = SkillChoice::default();
    for e in entries {
        if e.kind == Kind::Plugin {
            if let Some(state) = default_state_of(&e.id) {
                choice.states.insert(e.id.clone(), state);
            }
        }
    }
    choice
}

/// The rules that apply to a project and an agent profile, weakest first.
pub fn rule_layers(rules: &[SkillRule], project: Option<&str>, agent: Option<&str>) -> Vec<Layer> {
    let mut layers: Vec<Layer> = rules
        .iter()
        .filter_map(|r| {
            let (p, a) = (r.project_id.as_deref(), r.agent_id.as_deref());
            let source = match (p, a) {
                (None, None) => Source::All,
                (None, Some(_)) => Source::Model,
                (Some(_), None) => Source::Project,
                (Some(_), Some(_)) => Source::ProjectModel,
            };
            let applies = (p.is_none() || p == project) && (a.is_none() || a == agent);
            applies.then(|| (source, r.choice.clone()))
        })
        .collect();
    layers.sort_by_key(|(source, _)| *source);
    layers
}

/// A plan step's `skills` and `modes` as choices about the installed `entries`: a named skill of a
/// plugin turns its plugin on. `entries` must be those of the step's agent program.
pub fn plan_choice(
    entries: &[Entry],
    skills: &[String],
    modes: &BTreeMap<String, String>,
) -> SkillChoice {
    let mut choice = SkillChoice::default();
    for name in skills {
        let plain = entries.iter().find(|e| &e.id == name);
        let entry = plain.or_else(|| entries.iter().find(|e| e.has_skill(name)));
        if let Some(e) = entry {
            choice.states.insert(e.id.clone(), SkillState::On);
        }
    }
    for e in entries {
        if let Some(level) = modes.get(plugin_name(&e.id)) {
            choice.modes.insert(e.id.clone(), level.clone());
        }
    }
    choice
}

/// The final state and level of one id. `layers` go from the weakest; levels outside `levels` are
/// ignored. A level wakes a switched-off plugin only when it comes from a stronger source.
pub fn resolve(id: &str, levels: &[String], layers: &[Layer]) -> Resolved {
    let mut state = (Source::Default, None);
    let mut level = (Source::Default, None);
    for (source, choice) in layers {
        if let Some(s) = choice.states.get(id) {
            state = (*source, Some(*s));
        }
        if let Some(l) = choice.modes.get(id).filter(|l| levels.contains(l)) {
            level = (*source, Some(l.clone()));
        }
    }
    if state.1 == Some(SkillState::Off) {
        let wakes = level.0 > state.0 && level.1.as_deref() != Some("off");
        if !wakes {
            return Resolved {
                state: state.1,
                level: None,
                source: state.0,
            };
        }
        state = (level.0, Some(SkillState::On));
    }
    Resolved {
        state: state.1,
        level: level.1,
        source: state.0.max(level.0),
    }
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
