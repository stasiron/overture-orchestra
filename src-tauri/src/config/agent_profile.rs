//! One agent profile; its switch helpers are in `providers.rs`.

use serde::{Deserialize, Serialize};

use super::model::Provider;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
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
    /// false = switched off in Settings → Agents.
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Levels of `efforts` switched off in Settings → Agents.
    #[serde(default)]
    pub disabled_efforts: Vec<String>,
}

fn yes() -> bool {
    true
}

impl Default for AgentProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            provider: Provider::default(),
            command: String::new(),
            args: Vec::new(),
            instructions_args: None,
            color: String::new(),
            model: None,
            efforts: Vec::new(),
            default_effort: None,
            use_for: String::new(),
            enabled: yes(),
            disabled_efforts: Vec::new(),
        }
    }
}
