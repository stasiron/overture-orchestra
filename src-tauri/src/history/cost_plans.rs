//! "By plan": what each plan's steps and orchestrator cost, next to plain terminals.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::cost::{add_usd, Conversation};
use crate::pty::SessionKind;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
#[serde(rename_all = "camelCase")]
pub enum RowKind {
    #[default]
    Plan,
    /// Orchestrator sessions that were not opened for a plan.
    NoPlan,
    /// Agent terminals outside any plan, to compare with the plain agent.
    Terminals,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanCost {
    pub kind: RowKind,
    /// Empty (and `plan_id` None) for the two rows that are not plans.
    pub project_id: String,
    pub plan_id: Option<String>,
    pub steps_usd: Option<f64>,
    pub orchestrator_usd: Option<f64>,
    pub total_usd: Option<f64>,
    pub steps: u32,
    /// Conversations of this row that reported no cost; the sums leave them out.
    pub uncosted: u32,
}

#[derive(Default)]
struct Row {
    cost: PlanCost,
    steps: BTreeSet<u32>,
    newest_ms: u64,
}

/// Plans newest first, then the two other rows.
pub fn plan_costs(convs: &[Conversation<'_>]) -> Vec<PlanCost> {
    let mut rows: BTreeMap<(RowKind, &str, Option<&str>), Row> = BTreeMap::new();
    for c in convs {
        let r = c.first;
        let plan = r.plan_id.as_deref();
        let key = match (&r.kind, plan) {
            (SessionKind::Task, Some(_)) => (RowKind::Plan, r.project_id.as_str(), plan),
            (SessionKind::Orchestrator, Some(_)) => (RowKind::Plan, r.project_id.as_str(), plan),
            (SessionKind::Orchestrator, None) => (RowKind::NoPlan, "", None),
            (SessionKind::Manual, _) => (RowKind::Terminals, "", None),
            _ => continue,
        };
        let row = rows.entry(key).or_default();
        row.newest_ms = row.newest_ms.max(r.ts_ms);
        row.cost.uncosted += u32::from(c.usd.is_none());
        row.cost.total_usd = add_usd(row.cost.total_usd, c.usd);
        if r.kind == SessionKind::Task {
            row.steps.extend(r.step);
            row.cost.steps_usd = add_usd(row.cost.steps_usd, c.usd);
        }
        if r.kind == SessionKind::Orchestrator {
            row.cost.orchestrator_usd = add_usd(row.cost.orchestrator_usd, c.usd);
        }
    }
    let mut out: Vec<_> = rows.into_iter().collect();
    out.sort_by(|a, b| (a.0 .0.cmp(&b.0 .0)).then(b.1.newest_ms.cmp(&a.1.newest_ms)));
    out.into_iter()
        .map(|((kind, project, plan), row)| PlanCost {
            kind,
            project_id: project.into(),
            plan_id: plan.map(String::from),
            steps: row.steps.len() as u32,
            ..row.cost
        })
        .collect()
}
