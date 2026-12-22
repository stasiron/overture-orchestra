use serde::{Deserialize, Serialize};

/// Local model (Ollama): summaries and an optional local coding agent.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LocalModelConfig {
    /// Summaries off by default.
    pub enabled: bool,
    pub command: String,
    /// "" = not chosen.
    pub summary_model: String,
    /// "" = no local coding agent.
    pub code_model: String,
    /// Language of the summaries.
    pub language: String,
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
            code_model: String::new(),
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
mod tests {
    use super::*;

    #[test]
    fn defaults_are_off() {
        let c = LocalModelConfig::default();
        assert!(!c.enabled);
        assert_eq!(c.command, "ollama");
        assert_eq!(c.language, "Polish");
        assert!(c.warnings().is_empty());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let c: LocalModelConfig = serde_json::from_str(r#"{"summaryModel":"m:1b"}"#).unwrap();
        assert_eq!(c.summary_model, "m:1b");
        assert_eq!(c.command, "ollama");
        assert!(!c.enabled);
    }

    #[test]
    fn serializes_camel_case() {
        let v = serde_json::to_value(LocalModelConfig::default()).unwrap();
        assert!(v.get("summaryModel").is_some() && v.get("codeModel").is_some());
    }

    #[test]
    fn enabled_without_model_warns() {
        let c = LocalModelConfig {
            enabled: true,
            ..Default::default()
        };
        assert_eq!(c.warnings().len(), 1);
        let ok = LocalModelConfig {
            summary_model: "m:1b".into(),
            ..c
        };
        assert!(ok.warnings().is_empty());
        let cloud = LocalModelConfig {
            summary_model: "gemma4:cloud".into(),
            ..ok
        };
        assert!(cloud.warnings()[0].contains("gemma4:cloud runs in the cloud"));
    }

    #[test]
    fn cloud_model_names() {
        for cloud in [
            "gemma4:cloud",
            "gpt-oss:20b-cloud",
            " me/x:Cloud ",
            "x:7B-CLOUD",
        ] {
            assert!(is_cloud_model(cloud), "{cloud}");
        }
        for local in [
            "",
            "gemma3:4b",
            "cloud",
            "my-cloud",
            "cloud:7b",
            "host:5000/x-cloud",
        ] {
            assert!(!is_cloud_model(local), "{local}");
        }
    }
}
