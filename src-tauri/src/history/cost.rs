//! What sessions cost (Claude Code's own estimate at API list prices), per plan and per
//! ponytail level. agy reports no cost: its work stays unknown, never 0.

use std::collections::HashMap;

use serde::Serialize;

use super::bugs::Bugs;
use super::cost_plans::{plan_costs, PlanCost};
use super::cost_skills::{skill_costs, SkillCost};
use super::HistoryRecord;

/// One conversation's cost. The status line's total only grows, until `/clear` or a resume
/// from zero starts it again; then the peak reached so far stays and the new run adds to it.
/// shortcut: a new run that passes the old peak before 2O next looks reads as the same run;
/// telling them apart needs Claude's new conversation id at every record.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spend {
    done: f64,
    last: f64,
}

impl Spend {
    pub fn see(spend: &mut Option<Spend>, usd: f64) {
        let s = spend.get_or_insert_with(Spend::default);
        if usd < s.last {
            s.done += s.last;
        }
        s.last = usd;
    }

    pub fn total(self) -> f64 {
        self.done + self.last
    }
}

/// The sum of the known amounts; None when there is none.
pub fn add_usd(sum: Option<f64>, usd: Option<f64>) -> Option<f64> {
    usd.map_or(sum, |v| Some(sum.unwrap_or(0.0) + v))
}

/// One agent conversation: what it was for (its first record) and what it cost.
pub struct Conversation<'a> {
    pub first: &'a HistoryRecord,
    pub usd: Option<f64>,
}

/// Agent sessions only (no shells, no local model jobs), grouped by conversation as in
/// `tokens.rs`, so a resumed conversation with a growing cost counts once.
pub fn conversations(records: &[HistoryRecord]) -> Vec<Conversation<'_>> {
    let mut ids: HashMap<&str, &str> = HashMap::new();
    for r in records {
        if let Some(c) = &r.conversation_id {
            ids.entry(&r.session_id).or_insert(c);
        }
    }
    let mut all: HashMap<(&str, &str), (&HistoryRecord, Option<Spend>)> = HashMap::new();
    for r in records.iter().filter(|r| r.agent_id.is_some()) {
        let id = ids.get(r.session_id.as_str()).copied();
        let key = (r.project_id.as_str(), id.unwrap_or(&r.session_id));
        let c = all.entry(key).or_insert((r, None));
        if let Some(usd) = r.cost_usd {
            Spend::see(&mut c.1, usd);
        }
    }
    all.into_values()
        .map(|(first, spend)| Conversation {
            first,
            usd: spend.map(Spend::total),
        })
        .collect()
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CostReport {
    pub plans: Vec<PlanCost>,
    pub skills: Vec<SkillCost>,
}

/// Records are expected oldest first.
pub fn cost_report(records: &[HistoryRecord], bugs: &Bugs) -> CostReport {
    let convs = conversations(records);
    CostReport {
        plans: plan_costs(&convs),
        skills: skill_costs(records, &convs, bugs),
    }
}

#[cfg(test)]
#[path = "cost_tests.rs"]
mod tests;
