//! "By skill level": plan steps per agent and ponytail level, with cost and results.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use super::bugs::Bugs;
use super::cost::{add_usd, Conversation};
use super::HistoryRecord;
use crate::config::{SkillChoice, SkillState};
use crate::pty::SessionKind;
use crate::skills::plugins::plugin_name;

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillCost {
    pub agent_id: String,
    /// The ponytail level 2O started the step with; "none" when it set none.
    pub level: String,
    pub steps: u32,
    /// Median over the steps with a known cost.
    pub median_usd: Option<f64>,
    /// Steps with more than one session.
    pub reopened: u32,
    pub bugs: u32,
}

fn level(skills: &SkillChoice) -> String {
    let ponytail = |id: &str| plugin_name(id) == "ponytail";
    let off = |(id, s): (&String, &SkillState)| ponytail(id) && *s == SkillState::Off;
    if skills.states.iter().any(off) {
        return "off".into();
    }
    let mode = skills.modes.iter().find(|(id, _)| ponytail(id));
    mode.map_or("none", |(_, l)| l).into()
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    (n > 0).then(|| (v[(n - 1) / 2] + v[n / 2]) / 2.0)
}

/// A step counts once, for the agent and level of its first session; its cost is all of it.
pub fn skill_costs(
    records: &[HistoryRecord],
    convs: &[Conversation<'_>],
    bugs: &Bugs,
) -> Vec<SkillCost> {
    type Step<'a> = (&'a str, &'a str, u32);
    fn step_of(r: &HistoryRecord) -> Option<Step<'_>> {
        let step = (r.kind == SessionKind::Task).then_some(r.step)??;
        Some((&r.project_id, r.plan_id.as_deref()?, step))
    }
    let mut steps: HashMap<Step, (&HistoryRecord, HashSet<&str>)> = HashMap::new();
    for r in records.iter().filter(|r| r.agent_id.is_some()) {
        if let Some(key) = step_of(r) {
            let s = steps.entry(key).or_insert_with(|| (r, HashSet::new()));
            s.1.insert(&r.session_id);
        }
    }
    let mut usd: HashMap<Step, Option<f64>> = HashMap::new();
    for c in convs {
        if let Some(key) = step_of(c.first) {
            let sum = usd.entry(key).or_default();
            *sum = add_usd(*sum, c.usd);
        }
    }
    let mut rows: BTreeMap<(String, String), (SkillCost, Vec<f64>)> = BTreeMap::new();
    for (key, (first, sessions)) in steps {
        let agent = first.agent_id.clone().unwrap_or_default();
        let level = level(&first.skills);
        let (row, costs) = rows.entry((agent, level)).or_default();
        row.steps += 1;
        row.reopened += u32::from(sessions.len() > 1);
        let owned = (key.0.to_string(), key.1.to_string(), key.2);
        row.bugs += bugs.get(&owned).copied().unwrap_or(0);
        costs.extend(usd.get(&key).copied().flatten());
    }
    rows.into_iter()
        .map(|((agent_id, level), (row, costs))| SkillCost {
            agent_id,
            level,
            median_usd: median(costs),
            ..row
        })
        .collect()
}
