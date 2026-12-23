//! The level of the ponytail plugin in a Claude Code session, from the prompts the human sends.

use std::path::Path;

/// The level a prompt switches ponytail to; None when the prompt is about something else.
/// The same commands as in ponytail's own `ponytail-mode-tracker.js` (5.3.3).
pub fn level_from_prompt(prompt: &str) -> Option<&'static str> {
    let text = prompt.trim().to_lowercase();
    let plain = text.trim_end_matches(|c: char| ".!?".contains(c) || c.is_whitespace());
    if plain == "stop ponytail" || plain == "normal mode" {
        return Some("off");
    }
    let mut words = text.split_whitespace();
    if !matches!(words.next(), Some("/ponytail" | "/ponytail:ponytail")) {
        return None;
    }
    let level = words.next()?;
    ["off", "lite", "full", "ultra"]
        .into_iter()
        .find(|l| *l == level)
}

/// Whether Claude Code lists the plugin as installed.
pub fn installed(home: &Path) -> bool {
    std::fs::read_to_string(home.join(".claude/plugins/installed_plugins.json"))
        .is_ok_and(|t| t.contains("\"ponytail@"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_level_from_commands_only() {
        assert_eq!(level_from_prompt("/ponytail:ponytail lite"), Some("lite"));
        assert_eq!(level_from_prompt(" /Ponytail ULTRA\n"), Some("ultra"));
        assert_eq!(level_from_prompt("Stop ponytail."), Some("off"));
        for other in [
            "",
            "/ponytail",
            "/ponytail default full",
            "/ponytail-review full",
            "use ponytail lite",
        ] {
            assert_eq!(level_from_prompt(other), None, "{other}");
        }
    }

    #[test]
    fn finds_the_installed_plugin() {
        let home = tempfile::tempdir().unwrap();
        assert!(!installed(home.path()));
        let dir = home.path().join(".claude/plugins");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("installed_plugins.json");
        std::fs::write(&file, r#"{"plugins":{"other@x":[]}}"#).unwrap();
        assert!(!installed(home.path()));
        std::fs::write(&file, r#"{"plugins":{"ponytail@ponytail":[]}}"#).unwrap();
        assert!(installed(home.path()));
    }
}
