use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::model_names::full_name;

/// What 2O uses a downloaded model for; a coding model can also make summaries.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ModelRole {
    Summary,
    Coding,
}

/// Local model (Ollama): summaries and optional local coding agents.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LocalModelConfig {
    /// Summaries off by default.
    pub enabled: bool,
    pub command: String,
    /// "" = not chosen.
    pub summary_model: String,
    /// The person's own choices by model name; other models get the recommended role.
    pub roles: BTreeMap<String, ModelRole>,
    /// Chosen context in tokens by model name; other models get the default one.
    pub contexts: BTreeMap<String, u64>,
    /// Language of the summaries.
    pub language: String,
}

/// Reads the settings; the single `codeModel` of 2O up to 0.10.0 becomes a role.
pub(super) fn load<'de, D: Deserializer<'de>>(d: D) -> Result<LocalModelConfig, D::Error> {
    #[derive(Deserialize)]
    struct Stored {
        #[serde(default, rename = "codeModel")]
        code_model: String,
        #[serde(flatten)]
        config: LocalModelConfig,
    }
    let Stored {
        code_model,
        mut config,
    } = Stored::deserialize(d)?;
    if !code_model.trim().is_empty() {
        let role = config.roles.entry(full_name(&code_model));
        role.or_insert(ModelRole::Coding);
    }
    Ok(config)
}

/// Whether Ollama would run `model` on its servers: tag `cloud`, or a tag ending with `-cloud`, in any
/// letter case (checked on 2026-12-22 in Ollama's source, `internal/modelref/modelref.go`).
pub fn is_cloud_model(model: &str) -> bool {
    model.trim().rsplit_once(':').is_some_and(|(_, tag)| {
        let tag = tag.trim().to_lowercase();
        tag == "cloud" || (tag.ends_with("-cloud") && !tag.contains('/'))
    })
}

impl Default for LocalModelConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            command: "ollama".into(),
            summary_model: String::new(),
            roles: BTreeMap::new(),
            contexts: BTreeMap::new(),
            language: "Polish".into(),
        }
    }
}

impl LocalModelConfig {
    /// Non-blocking problems (English, shown in the UI).
    pub fn warnings(&self) -> Vec<String> {
        let mut w = Vec::new();
        if self.enabled && self.summary_model.trim().is_empty() {
            w.push("Summaries are turned on but no summary model is chosen".to_string());
        }
        if self.enabled && is_cloud_model(&self.summary_model) {
            w.push(format!(
                "Summary model {} runs in the cloud; 2O makes summaries only with local models",
                self.summary_model.trim()
            ));
        }
        if self.command.trim().is_empty() {
            w.push("Local model command is empty".to_string());
        }
        w
    }
}

#[cfg(test)]
#[path = "local_model_tests.rs"]
mod tests;
