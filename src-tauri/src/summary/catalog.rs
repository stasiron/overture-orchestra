//! The candidate models (`resources/local-models.json`, built into the app like the orchestrator
//! instruction) and what Ollama has on this computer, for the Local model settings.

use serde::{Deserialize, Serialize};

use super::ollama::{detect, list_models};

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
    pub note: String,
    pub source: String,
}

/// The built-in catalog; empty if the file is broken (a test keeps it valid).
pub fn catalog() -> Vec<CatalogModel> {
    serde_json::from_str(CATALOG_JSON).unwrap_or_default()
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalModels {
    pub catalog: Vec<CatalogModel>,
    /// `None` = Ollama is not installed (or `command` does not run).
    pub ollama_version: Option<String>,
    /// Names from `ollama list`; empty when Ollama or its server is not running.
    pub downloaded: Vec<String>,
}

/// Catalog plus the state of Ollama behind `command`.
pub fn local_models(command: &str) -> LocalModels {
    let ollama_version = detect(command);
    let downloaded = if ollama_version.is_some() {
        list_models(command)
    } else {
        Vec::new()
    };
    LocalModels {
        catalog: catalog(),
        ollama_version,
        downloaded,
    }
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
        let m = local_models("definitely-not-ollama-xyz");
        assert_eq!(m.ollama_version, None);
        assert!(m.downloaded.is_empty());
        assert!(!m.catalog.is_empty());
    }
}
