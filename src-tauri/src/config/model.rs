use serde::{Deserialize, Serialize};

pub use super::agent_profile::AgentProfile;
pub use super::skill_rules::{SkillChoice, SkillRule, SkillState};
pub use super::ui::UiConfig;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub version: u32,
    pub projects: Vec<Project>,
    pub agents: Vec<AgentProfile>,
    pub orchestrator: OrchestratorConfig,
    /// One line; placeholders: {step} {plan_path} {plan_title} {project_name} {branch}.
    pub task_prompt_template: String,
    pub parallel_limits: ParallelLimits,
    /// None = `<app_local_data_dir>/worktrees`.
    pub worktree_root: Option<String>,
    pub ui: UiConfig,
    /// Providers turned off in Settings: their agents are hidden and cannot start.
    #[serde(default)]
    pub disabled_providers: Vec<Provider>,
    /// Local model (Ollama) settings; see `local_model.rs`.
    #[serde(default, deserialize_with = "super::local_model::load")]
    pub local_model: super::local_model::LocalModelConfig,
    /// Skills and plugins switched centrally; see `skill_rules.rs`.
    #[serde(default)]
    pub skill_rules: Vec<SkillRule>,
    /// Educational mode.
    #[serde(default, deserialize_with = "super::learning::lenient")]
    pub learning: super::learning::LearningConfig,
}

/// Max parallel Task sessions per provider (1..=20).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ParallelLimits {
    pub claude: u32,
    pub antigravity: u32,
    pub codex: u32,
    pub custom: u32,
}

impl ParallelLimits {
    pub fn for_provider(&self, p: &Provider) -> u32 {
        match p {
            Provider::Claude => self.claude,
            Provider::Antigravity => self.antigravity,
            Provider::Codex => self.codex,
            Provider::Custom => self.custom,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    pub color: String,
    pub github_enabled: bool,
    /// Trust step folders in Antigravity: None = not asked yet.
    #[serde(default)]
    pub trust_agy_worktrees: Option<bool>,
    /// Only hides agent elements in the UI; nothing is blocked.
    #[serde(default)]
    pub hide_ai: bool,
    /// Run `git fetch` while the project is open.
    #[serde(default = "yes")]
    pub auto_fetch: bool,
    /// Educational mode in this project.
    #[serde(default = "yes")]
    pub learning: bool,
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Claude,
    Antigravity,
    Codex,
    Custom,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OrchestratorConfig {
    pub agent_id: String,
    /// None = the agent's default effort.
    #[serde(default)]
    pub effort: Option<String>,
    pub instructions_template: String,
    /// Review of the merged code when a wave is closed: one of `REVIEW_LEVELS`.
    #[serde(default = "auto")]
    pub review: String,
}

pub(super) fn auto() -> String {
    "auto".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_provider_maps_each_provider() {
        let l = ParallelLimits {
            claude: 1,
            antigravity: 2,
            codex: 3,
            custom: 4,
        };
        assert_eq!(l.for_provider(&Provider::Claude), 1);
        assert_eq!(l.for_provider(&Provider::Antigravity), 2);
        assert_eq!(l.for_provider(&Provider::Codex), 3);
        assert_eq!(l.for_provider(&Provider::Custom), 4);
    }

    #[test]
    fn enums_serialize_lowercase() {
        assert_eq!(
            serde_json::to_string(&Provider::Antigravity).unwrap(),
            "\"antigravity\""
        );
    }
}
