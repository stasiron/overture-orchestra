//! The level of the ponytail plugin in a Claude Code session, from the prompts the human sends.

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
}
