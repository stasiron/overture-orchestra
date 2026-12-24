use serde::{Deserialize, Serialize};

use crate::config::{Provider, SkillChoice};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SessionKind {
    Orchestrator,
    Task,
    #[default]
    Manual,
    Shell,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    #[default]
    Running,
    Waiting,
    Exited,
}

/// Everything the UI needs to show one terminal session.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: String,
    pub project_id: String,
    pub agent_id: Option<String>,
    pub provider: Option<Provider>,
    pub kind: SessionKind,
    /// Plan id of a task or orchestrator session ("<slug>" or "<repo>/<slug>").
    pub plan_id: Option<String>,
    pub step: Option<u32>,
    pub cwd: String,
    pub branch: Option<String>,
    /// Reasoning level the agent was started with (None = its default or none).
    pub effort: Option<String>,
    /// Resolved skills and plugin modes (only non-default entries).
    #[serde(default)]
    pub skills: SkillChoice,
    /// Agent conversation id when 2O knows it (Claude: set by 2O; resumed: given).
    pub conversation_id: Option<String>,
    /// The agent conversation has at least one message, so it can be resumed.
    pub has_history: bool,
    pub status: SessionStatus,
    pub exit_code: Option<i32>,
    pub started_at_ms: u64,
    pub title: String,
}

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_for_the_frontend() {
        let info = SessionInfo {
            id: "s1".into(),
            project_id: "p1".into(),
            agent_id: Some("claude-sonnet".into()),
            provider: Some(Provider::Claude),
            kind: SessionKind::Manual,
            plan_id: None,
            step: None,
            cwd: "C:/p".into(),
            branch: None,
            effort: Some("high".into()),
            skills: SkillChoice::default(),
            conversation_id: None,
            has_history: false,
            status: SessionStatus::Waiting,
            exit_code: None,
            started_at_ms: 1,
            title: "Claude Sonnet".into(),
        };
        let json = serde_json::to_value(&info).unwrap();
        assert_eq!(json["projectId"], "p1");
        assert_eq!(json["effort"], "high");
        assert_eq!(json["kind"], "manual");
        assert_eq!(json["status"], "waiting");
        assert_eq!(json["provider"], "claude");
        assert_eq!(json["startedAtMs"], 1);
    }
}
