//! The skills CLI registry, `~/.agents/.skill-lock.json`. Read only; anything unexpected
//! (missing, broken, another version) means "nothing is known", never an error.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

const FILE: &str = ".agents/.skill-lock.json";
const VERSION: u64 = 3;

/// Every skill the CLI installed, with its source when the entry names one.
pub(super) fn read_sources(home: &Path) -> HashMap<String, Option<String>> {
    let json = std::fs::read_to_string(home.join(FILE))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|v| v["version"].as_u64() == Some(VERSION));
    let Some(skills) = json.as_ref().and_then(|v| v["skills"].as_object()) else {
        return HashMap::new();
    };
    skills
        .iter()
        .map(|(name, entry)| (name.clone(), entry["source"].as_str().map(String::from)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> HashMap<String, Option<String>> {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".agents")).unwrap();
        std::fs::write(home.path().join(FILE), text).unwrap();
        read_sources(home.path())
    }

    #[test]
    fn reads_sources_of_version_3() {
        let s = read(r#"{"version":3,"skills":{"a":{"source":"o/r"},"b":{}},"dismissed":{}}"#);
        assert_eq!(s["a"].as_deref(), Some("o/r"));
        assert_eq!(s["b"], None);
    }

    #[test]
    fn missing_broken_or_other_version_is_empty() {
        let home = tempfile::tempdir().unwrap();
        assert!(read_sources(home.path()).is_empty());
        assert!(read("{ not json").is_empty());
        assert!(read(r#"{"version":4,"skills":{"a":{"source":"o/r"}}}"#).is_empty());
        assert!(read(r#"{"version":3,"skills":[]}"#).is_empty());
        assert!(read("[]").is_empty());
    }
}
