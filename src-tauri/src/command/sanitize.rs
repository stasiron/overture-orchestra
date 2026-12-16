const MAX_PROMPT_CHARS: usize = 2000;
/// Characters that cmd.exe or the shell would interpret.
const REMOVED: &[char] = &['"', '^', '&', '|', '<', '>', '%', '!', '`'];

/// One-line, shell-safe prompt: newlines and tabs become spaces, shell metacharacters
/// are removed, runs of spaces collapse, and the result is trimmed to 2000 characters.
pub fn sanitize_prompt(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if matches!(c, '\r' | '\n' | '\t') {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !REMOVED.contains(c))
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = collapsed.chars().take(MAX_PROMPT_CHARS).collect();
    cut.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newlines_and_tabs_become_single_spaces() {
        assert_eq!(
            sanitize_prompt("fix\r\nthe\tbug\n\n now"),
            "fix the bug now"
        );
    }

    #[test]
    fn removes_shell_metacharacters() {
        assert_eq!(
            sanitize_prompt(r#"say "hi" & echo ^x | y <a> 100% !b `c`"#),
            "say hi echo x y a 100 b c"
        );
    }

    #[test]
    fn trims_and_keeps_polish_letters() {
        assert_eq!(
            sanitize_prompt("  zażółć gęślą jaźń  "),
            "zażółć gęślą jaźń"
        );
    }

    #[test]
    fn limits_length_to_2000_chars() {
        let long = "ł".repeat(2500);
        assert_eq!(sanitize_prompt(&long).chars().count(), 2000);
    }

    #[test]
    fn empty_input_stays_empty() {
        assert_eq!(sanitize_prompt(" \n\t "), "");
    }
}
