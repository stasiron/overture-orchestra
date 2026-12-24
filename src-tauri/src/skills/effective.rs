//! The one answer to "which skills, at which level, does this session get".

use std::path::Path;

use serde::{Deserialize, Serialize, Serializer};

use super::inventory::{inventory, Entry, Kind};
use super::plugins::plugin_name;
use super::policy::{builtin_choice, plan_choice, resolve, rule_layers, Source};
use super::step_choices;
use crate::config::{AgentProfile, AppConfig, Project, Provider, SkillChoice, SkillState};
use crate::plan::{list::read_plan, PlanStep};

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveSkill {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub description: String,
    pub providers: Vec<Provider>,
    /// None = "default": 2O sets nothing.
    #[serde(serialize_with = "state_or_default")]
    pub state: Option<SkillState>,
    /// None = not set by 2O, or the plugin is off.
    pub level: Option<String>,
    pub levels: Vec<String>,
    pub source: Source,
    /// false = the program cannot switch a skill off for one session (Antigravity).
    pub enforced: bool,
    /// Estimate of what its names and descriptions add to every session.
    pub list_tokens: u32,
}

fn state_or_default<S: Serializer>(state: &Option<SkillState>, s: S) -> Result<S::Ok, S::Error> {
    match state {
        Some(state) => state.serialize(s),
        None => s.serialize_str("default"),
    }
}

/// Whose session it is; None = any.
#[derive(Default)]
pub struct Session<'a> {
    pub project: Option<&'a Project>,
    pub agent: Option<&'a AgentProfile>,
    pub step: Option<&'a PlanStep>,
    /// The human's choice for the step on the board.
    pub board: Option<SkillChoice>,
}

pub fn effective_entries(
    cfg: &AppConfig,
    home: Option<&Path>,
    s: Session,
) -> Vec<(Entry, EffectiveSkill)> {
    let provider = s.agent.map(|a| &a.provider);
    let mut entries = inventory(home, s.project.map(|p| Path::new(&p.path)));
    entries.retain(|e| provider.is_none_or(|p| e.providers.contains(p)));
    let p_id = s.project.map(|p| p.id.as_str());
    let a_id = s.agent.map(|a| a.id.as_str());
    let mut layers = vec![(Source::Default, builtin_choice(&entries))];
    layers.extend(rule_layers(&cfg.skill_rules, p_id, a_id));
    if let Some(step) = s.step {
        layers.push((
            Source::Plan,
            plan_choice(&entries, &step.skills, &step.modes),
        ));
    }
    layers.extend(s.board.map(|c| (Source::Board, c)));
    let claude = Provider::Claude;
    entries
        .into_iter()
        .map(|e| {
            let levels = e.levels(provider);
            let r = resolve(&e.id, levels, &layers);
            let enforced = provider.map_or(e.providers.contains(&claude), |p| *p == claude);
            let eff = EffectiveSkill {
                name: plugin_name(&e.id).to_string(),
                kind: e.kind,
                description: e.description.clone(),
                state: r.state,
                level: r.level,
                levels: levels.to_vec(),
                source: r.source,
                enforced,
                providers: e.providers.clone(),
                list_tokens: e.list_tokens,
                id: e.id.clone(),
            };
            (e, eff)
        })
        .collect()
}

pub fn effective(cfg: &AppConfig, home: Option<&Path>, s: Session) -> Vec<EffectiveSkill> {
    effective_entries(cfg, home, s)
        .into_iter()
        .map(|(_, e)| e)
        .collect()
}

/// What the UI asks about; `step` needs `plan_id` and `project_id`.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SkillScope {
    pub project_id: Option<String>,
    /// None with a step = the step's own agent.
    pub agent_id: Option<String>,
    pub plan_id: Option<String>,
    pub step: Option<u32>,
}

/// [`effective`] for ids from the UI; `choices` = the file of [`step_choices`].
pub fn effective_for(
    cfg: &AppConfig,
    home: Option<&Path>,
    choices: &Path,
    scope: &SkillScope,
) -> Result<Vec<EffectiveSkill>, String> {
    let mut session = Session::default();
    if let Some(id) = &scope.project_id {
        let p = cfg.projects.iter().find(|p| &p.id == id);
        session.project = Some(p.ok_or_else(|| format!("Project not found: {id}"))?);
    }
    let plan = match (session.project, &scope.plan_id) {
        (Some(p), Some(id)) => {
            Some(read_plan(Path::new(&p.path), id).ok_or_else(|| format!("Plan not found: {id}"))?)
        }
        _ => None,
    };
    if let (Some(project), Some(plan), Some(n)) = (session.project, &plan, scope.step) {
        let step = plan.step(n);
        session.step = Some(step.ok_or_else(|| format!("Step {n} not found in {}", plan.id))?);
        session.board = step_choices::find(choices, &project.id, &plan.id, n);
    }
    if let Some(id) = scope
        .agent_id
        .as_ref()
        .or(session.step.map(|s| &s.agent_id))
    {
        let a = cfg.agents.iter().find(|a| &a.id == id);
        session.agent = Some(a.ok_or_else(|| format!("Agent not found: {id}"))?);
    }
    Ok(effective(cfg, home, session))
}

#[cfg(test)]
#[path = "effective_tests.rs"]
mod tests;
