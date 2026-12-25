//! Settings of the educational mode. An unknown value falls back to the default.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Frequency {
    #[default]
    Often,
    Normal,
    Rare,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    #[default]
    Move,
    Still,
}

/// How the local model writes for the robot.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Simple,
    Normal,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LearningConfig {
    #[serde(deserialize_with = "lenient")]
    pub enabled: bool,
    #[serde(deserialize_with = "lenient")]
    pub frequency: Frequency,
    #[serde(deserialize_with = "lenient")]
    pub motion: Motion,
    #[serde(deserialize_with = "lenient")]
    pub muted_topics: Vec<String>,
    /// The robot's local model; "" = the summary model.
    #[serde(deserialize_with = "lenient")]
    pub model: String,
    #[serde(deserialize_with = "lenient")]
    pub style: Style,
    /// The robot may speak without a click.
    #[serde(deserialize_with = "lenient")]
    pub self_talk: bool,
}

pub(super) fn lenient<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_config;
    use crate::config::{AppConfig, Project};

    #[test]
    fn old_config_without_learning_fields_loads() {
        let mut json = serde_json::to_value(default_config()).unwrap();
        json.as_object_mut().unwrap().remove("learning");
        let cfg: AppConfig = serde_json::from_value(json).unwrap();
        assert_eq!(cfg.learning, LearningConfig::default());
        assert!(!cfg.learning.enabled);

        let p: Project = serde_json::from_str(
            r##"{"id":"a","name":"A","path":"C:/a","color":"#112233","githubEnabled":false}"##,
        )
        .unwrap();
        assert!(p.learning);
    }

    #[test]
    fn unknown_values_become_defaults_one_by_one() {
        let c: LearningConfig = serde_json::from_str(
            r#"{"enabled":true,"frequency":"always","motion":"still","mutedTopics":7,"style":"poetry","selfTalk":"yes"}"#,
        )
        .unwrap();
        assert!(c.enabled);
        assert_eq!(c.frequency, Frequency::Often);
        assert_eq!(c.motion, Motion::Still);
        assert!(c.muted_topics.is_empty());
        assert_eq!(
            (c.style, c.self_talk, c.model.as_str()),
            (Style::Simple, false, "")
        );
    }
}
