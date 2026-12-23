//! The candidate models (`resources/local-models.json`, built into the app like the orchestrator
//! instruction) and what Ollama has on this computer, for the Local model settings.

use serde::{Deserialize, Serialize};

use super::model_info::model_info;
use super::ollama::{detect, list_models};
use super::roles::installed;
use crate::config::local_model::{is_cloud_model, LocalModelConfig, ModelRole};
use crate::config::model_names::variant_base;
use crate::hardware;

const CATALOG_JSON: &str = include_str!("../../resources/local-models.json");

/// One catalog entry; fields as in the JSON file (and `LocalModel` in `src/lib/logic/localModels.ts`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogModel {
    pub name: String,
    /// "summary" or "code".
    pub tier: String,
    pub download_gb: f64,
    pub min_vram_gb: f64,
    /// Longest context in thousands of tokens, from the model's page.
    pub context_k: u32,
    pub note: String,
    pub source: String,
}

/// The built-in catalog; empty if the file is broken (a test keeps it valid).
pub fn catalog() -> Vec<CatalogModel> {
    serde_json::from_str(CATALOG_JSON).unwrap_or_default()
}

/// One downloaded model as Settings and the launcher show it.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InstalledModel {
    pub name: String,
    pub recommended_role: ModelRole,
    /// Why this role is recommended, one short English sentence.
    pub reason: String,
    /// The person's choice, otherwise the recommended role.
    pub role: ModelRole,
    pub tools: bool,
    /// `None` = Ollama did not say.
    pub context_max: Option<u64>,
    /// The person's choice, otherwise the default one.
    pub context: u64,
    /// 0 for a cloud model.
    pub weights_mb: u64,
    pub kv_bytes_per_token: Option<u64>,
    /// 2O's copy of the model with `context`.
    pub variant: String,
    pub variant_ready: bool,
    /// `ollama show` answered (or was not needed); otherwise its agent stays as it is.
    #[serde(skip)]
    pub described: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalModels {
    pub catalog: Vec<CatalogModel>,
    /// `None` = Ollama is not installed (or `command` does not run).
    pub ollama_version: Option<String>,
    /// Names from `ollama list` without 2O's own copies; empty when Ollama or its server is not running.
    pub downloaded: Vec<String>,
    /// The same models with their role and context.
    pub models: Vec<InstalledModel>,
    /// `ollama list` answered; an empty list then really means no models.
    #[serde(skip)]
    pub listed: bool,
}

/// Catalog plus the state of Ollama behind the configured command.
pub fn local_models(config: &LocalModelConfig) -> LocalModels {
    let command = &config.command;
    let ollama_version = detect(command);
    let listed = ollama_version.as_ref().and_then(|_| list_models(command));
    let mut out = LocalModels {
        catalog: catalog(),
        ollama_version,
        listed: listed.is_some(),
        ..Default::default()
    };
    let all = listed.unwrap_or_default();
    if all.is_empty() {
        return out;
    }
    let vram_mb = hardware::detect()
        .gpus
        .iter()
        .filter_map(|g| g.vram_mb)
        .max();
    let names: Vec<String> = all.iter().map(|m| m.name.clone()).collect();
    for m in all.iter().filter(|m| variant_base(&m.name).is_none()) {
        let info = if is_cloud_model(&m.name) {
            None
        } else {
            model_info(command, &m.name, &m.id)
        };
        let model = installed(m, info, vram_mb, &out.catalog, config, &names);
        out.downloaded.push(m.name.clone());
        out.models.push(model);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_catalog_is_valid() {
        let raw: Vec<serde_json::Value> = serde_json::from_str(CATALOG_JSON).unwrap();
        let c = catalog();
        assert_eq!(c.len(), raw.len());
        assert!(c.len() >= 6);
        assert!(c.iter().all(|m| m.tier == "summary" || m.tier == "code"));
        assert!(c
            .iter()
            .all(|m| m.source.starts_with("https://ollama.com/library/")));
        assert!(c.iter().any(|m| m.tier == "summary"));
    }

    #[test]
    fn without_ollama_nothing_is_downloaded() {
        let m = local_models(&LocalModelConfig {
            command: "definitely-not-ollama-xyz".into(),
            ..Default::default()
        });
        assert_eq!(m.ollama_version, None);
        assert!(m.downloaded.is_empty() && m.models.is_empty());
        assert!(!m.listed);
        assert!(!m.catalog.is_empty());
    }
}
