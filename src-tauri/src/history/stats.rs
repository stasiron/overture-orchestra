//! Sessions and per-agent numbers computed from history records.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;

use super::{HistoryEvent, HistoryRecord};
use crate::pty::SessionKind;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub session_id: String,
    pub project_id: String,
    pub agent_id: Option<String>,
    pub kind: SessionKind,
    pub plan_id: Option<String>,
    pub step: Option<u32>,
    pub title: String,
    pub started_ms: u64,
    /// None while running, or when 2O was closed before the session ended.
    pub ended_ms: Option<u64>,
    pub waits: u32,
    pub exit_code: Option<i32>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentStats {
    pub agent_id: String,
    pub sessions: u32,
    /// Distinct plan steps whose session ended with exit code 0.
    pub steps_done: u32,
    /// Extra sessions for a plan step that already had one.
    pub reruns: u32,
    /// Average length of ended sessions (0 when none ended).
    pub avg_duration_s: u32,
    pub waits: u32,
}

/// One summary per session, newest first. Records are expected oldest first.
/// Branch summaries by the local model are not sessions and are left out.
pub fn summarize(records: &[HistoryRecord]) -> Vec<SessionSummary> {
    let mut by_id: HashMap<&str, SessionSummary> = HashMap::new();
    for r in records.iter().filter(|r| !r.is_summary()) {
        let s = by_id
            .entry(&r.session_id)
            .or_insert_with(|| SessionSummary {
                session_id: r.session_id.clone(),
                project_id: r.project_id.clone(),
                agent_id: r.agent_id.clone(),
                kind: r.kind.clone(),
                plan_id: r.plan_id.clone(),
                step: r.step,
                title: r.title.clone(),
                started_ms: r.ts_ms,
                ended_ms: None,
                waits: 0,
                exit_code: None,
            });
        match r.event {
            HistoryEvent::Started => s.started_ms = s.started_ms.min(r.ts_ms),
            HistoryEvent::Waiting => s.waits += 1,
            HistoryEvent::Resumed => {}
            HistoryEvent::Exited => {
                s.ended_ms = Some(r.ts_ms);
                s.exit_code = r.exit_code;
            }
        }
    }
    let mut out: Vec<SessionSummary> = by_id.into_values().collect();
    out.sort_by(|a, b| {
        b.started_ms
            .cmp(&a.started_ms)
            .then(a.session_id.cmp(&b.session_id))
    });
    out
}

/// Numbers per agent profile, sorted by agent id. Sessions without an agent (shells) are left out.
pub fn agent_stats(sessions: &[SessionSummary]) -> Vec<AgentStats> {
    let mut oldest_first: Vec<&SessionSummary> = sessions.iter().collect();
    oldest_first.sort_by_key(|s| s.started_ms);
    let mut stats: BTreeMap<String, AgentStats> = BTreeMap::new();
    let mut durations: HashMap<String, (u64, u64)> = HashMap::new();
    let mut seen_steps: HashSet<(String, u32)> = HashSet::new();
    let mut done_steps: HashSet<(String, String, u32)> = HashSet::new();
    for s in oldest_first {
        let Some(agent) = &s.agent_id else { continue };
        let a = stats.entry(agent.clone()).or_insert_with(|| AgentStats {
            agent_id: agent.clone(),
            ..Default::default()
        });
        a.sessions += 1;
        a.waits += s.waits;
        if let Some(end) = s.ended_ms {
            let d = durations.entry(agent.clone()).or_default();
            d.0 += end.saturating_sub(s.started_ms);
            d.1 += 1;
        }
        if let (SessionKind::Task, Some(plan), Some(step)) = (&s.kind, &s.plan_id, s.step) {
            if !seen_steps.insert((plan.clone(), step)) {
                a.reruns += 1;
            }
            if s.exit_code == Some(0) && done_steps.insert((agent.clone(), plan.clone(), step)) {
                a.steps_done += 1;
            }
        }
    }
    for (agent, (total_ms, n)) in durations {
        if let Some(a) = stats.get_mut(&agent) {
            a.avg_duration_s = (total_ms / n / 1000) as u32;
        }
    }
    stats.into_values().collect()
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
