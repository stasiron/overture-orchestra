//! Running task sessions per provider, against the parallel limits.

use serde::Serialize;

use crate::config::{AppConfig, Provider};
use crate::pty::{SessionInfo, SessionKind, SessionManager, SessionStatus};

pub const ORCHESTRATOR_WORKING: &str = "The orchestrator is still working; wait until it finishes";

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUsage {
    pub provider: Provider,
    pub running: usize,
    pub limit: u32,
}

/// (plan slug, step) of task sessions that are still alive.
pub fn running_steps(sessions: &SessionManager) -> Vec<(String, u32)> {
    sessions
        .list()
        .into_iter()
        .filter(|s| s.kind == SessionKind::Task && s.status != SessionStatus::Exited)
        .filter_map(|s| Some((s.plan_id?, s.step?)))
        .collect()
}

/// The project's orchestrator session is `running`: it may still be merging, so steps wait.
pub fn orchestrator_working(sessions: &[SessionInfo], project_id: &str) -> bool {
    sessions.iter().any(|s| {
        s.kind == SessionKind::Orchestrator
            && s.project_id == project_id
            && s.status == SessionStatus::Running
    })
}

pub fn provider_usage(cfg: &AppConfig, sessions: &SessionManager) -> Vec<ProviderUsage> {
    [
        Provider::Claude,
        Provider::Antigravity,
        Provider::Codex,
        Provider::Custom,
    ]
    .into_iter()
    .map(|p| ProviderUsage {
        running: sessions.running_tasks(&p),
        limit: cfg.parallel_limits.for_provider(&p),
        provider: p,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_running_orchestrator_of_the_project_holds_steps() {
        let orch = |project: &str, status| SessionInfo {
            project_id: project.into(),
            kind: SessionKind::Orchestrator,
            status,
            ..Default::default()
        };
        let working = |s, p| orchestrator_working(&[s], p);
        assert!(working(orch("p", SessionStatus::Running), "p"));
        assert!(!working(orch("p", SessionStatus::Waiting), "p"));
        assert!(!working(orch("q", SessionStatus::Running), "p"));
    }
}
