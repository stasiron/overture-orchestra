//! Which sessions count toward the parallel limit.

use super::{SessionInfo, SessionKind, SessionStatus};
use crate::config::Provider;

/// Only task sessions that are actively working count; waiting or finished ones do not.
pub fn counts_toward_limit(i: &SessionInfo, provider: &Provider) -> bool {
    i.kind == SessionKind::Task
        && i.provider.as_ref() == Some(provider)
        && i.status == SessionStatus::Running
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(status: SessionStatus) -> SessionInfo {
        SessionInfo {
            kind: SessionKind::Task,
            provider: Some(Provider::Claude),
            status,
            ..Default::default()
        }
    }

    #[test]
    fn counts_only_running_tasks() {
        let p = Provider::Claude;
        assert!(counts_toward_limit(&task(SessionStatus::Running), &p));
        assert!(!counts_toward_limit(&task(SessionStatus::Waiting), &p));
        assert!(!counts_toward_limit(&task(SessionStatus::Exited), &p));
        assert!(!counts_toward_limit(
            &task(SessionStatus::Running),
            &Provider::Codex
        ));
    }
}
