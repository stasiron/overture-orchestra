use serde::{Deserialize, Serialize};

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
    #[serde(default)]
    pub local_model: super::local_model::LocalModelConfig,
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
pub struct UiConfig {
    pub close_to_tray: bool,
    /// Offer to reopen the terminals that were open when 2O last closed.
    #[serde(default = "yes")]
    pub restore_sessions: bool,
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    pub color: String,
    pub github_enabled: bool,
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

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentProfile {
    /// kebab-case, unique, e.g. "claude-sonnet".
    pub id: String,
    pub label: String,
    pub provider: Provider,
    /// "claude" | "agy" | a path.
    pub command: String,
    /// Must contain "{prompt}"; may contain "{model}" and "{effort}".
    pub args: Vec<String>,
    /// May contain "{file}", e.g. ["--append-system-prompt-file","{file}"].
    pub instructions_args: Option<Vec<String>>,
    /// "#RRGGBB".
    pub color: String,
    /// Fills "{model}", e.g. "sonnet" or "gemini-4-neon".
    #[serde(default)]
    pub model: Option<String>,
    /// Reasoning levels this profile offers, e.g. ["low","medium","high"]; fills "{effort}".
    #[serde(default)]
    pub efforts: Vec<String>,
    #[serde(default)]
    pub default_effort: Option<String>,
    /// What the profile is for; shown to the orchestrator when it picks agents.
    #[serde(default)]
    pub use_for: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OrchestratorConfig {
    pub agent_id: String,
    /// None = the agent's default effort.
    #[serde(default)]
    pub effort: Option<String>,
    pub instructions_template: String,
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
