//! Running task sessions per provider, against the parallel limits.

use serde::Serialize;

use crate::config::{AppConfig, Provider};
use crate::pty::{SessionKind, SessionManager, SessionStatus};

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
        .filter_map(|s| Some((s.plan_slug?, s.step?)))
        .collect()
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
