//! Newer versions of the programs 2O works with (`winget upgrade`) and the plugins Claude Code
//! has. 2O only reads here; installing and updating happens in a visible terminal.

use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::hardware::run::quiet_for;

/// winget first refreshes its package list from the network.
const WINGET_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ProgramUpdate {
    /// The winget package id.
    pub id: String,
    pub version: String,
}

/// The rows of `winget upgrade` for `ids`: `<name> <id> <installed> <available>`. The headers are
/// in the system language and names contain spaces, so the id is the only fixed point.
pub fn parse_updates(table: &str, ids: &[String]) -> Vec<ProgramUpdate> {
    table
        .lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let at = words.iter().position(|w| ids.iter().any(|id| id == w))?;
            Some(ProgramUpdate {
                id: words[at].to_string(),
                version: words.get(at + 2)?.to_string(),
            })
        })
        .collect()
}

pub fn updates(ids: &[String]) -> Result<Vec<ProgramUpdate>, String> {
    let args = ["upgrade", "--source", "winget", "--disable-interactivity"];
    quiet_for("winget", &args, WINGET_TIMEOUT)
        .map(|table| parse_updates(&table, ids))
        .ok_or_else(|| "Could not check for updates: winget did not answer".into())
}

/// Plugins Claude Code lists as installed, as `<plugin>@<marketplace>`.
pub fn installed_plugins(home: &Path) -> Vec<String> {
    std::fs::read_to_string(home.join(".claude/plugins/installed_plugins.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| Some(v["plugins"].as_object()?.keys().cloned().collect()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_the_asked_programs() {
        let table = "Nazwa          Id                Wersja  Dostępna\r\n\
            ------------------------------------------------\r\n\
            Git            Git.Git           2.56.1  2.56.1.2\r\n\
            GitHub CLI     GitHub.cli        2.96.0  2.108.0\r\n\
            7-Zip 26 (x64) 7zip.7zip         26.02   26.06\r\n\
            Broken         OpenJS.NodeJS.LTS 26.13.1\r\n\
            4 upgrades available.\r\n";
        let ids = ["Git.Git", "GitHub.cli", "OpenJS.NodeJS.LTS"].map(String::from);
        let found = parse_updates(table, &ids);
        let rows: Vec<_> = found
            .iter()
            .map(|u| (u.id.as_str(), u.version.as_str()))
            .collect();
        assert_eq!(rows, [("Git.Git", "2.56.1.2"), ("GitHub.cli", "2.108.0")]);
    }

    #[test]
    fn lists_installed_plugins() {
        let home = tempfile::tempdir().unwrap();
        assert!(installed_plugins(home.path()).is_empty());
        let dir = home.path().join(".claude/plugins");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("installed_plugins.json");
        std::fs::write(&file, r#"{"plugins":{"ponytail@ponytail":[]}}"#).unwrap();
        assert_eq!(installed_plugins(home.path()), ["ponytail@ponytail"]);
        std::fs::write(&file, "broken").unwrap();
        assert!(installed_plugins(home.path()).is_empty());
    }
}
