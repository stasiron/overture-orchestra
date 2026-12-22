//! Finding Ollama and listing downloaded models (`ollama --version`, `ollama list`); making a prompt safe for it.

use crate::hardware::run::quiet;

/// `ollama version is 0.5.7` → `0.5.7`. When the client cannot reach the server it also prints a
/// warning line first, so the line with a version is searched for. Unknown wording → the last word.
pub fn parse_version(out: &str) -> Option<String> {
    let line = out.lines().find(|l| l.to_lowercase().contains("version"))?;
    let rest = line
        .split_once("version is")
        .map_or(line, |(_, after)| after);
    rest.split_whitespace().last().map(str::to_string)
}

/// Name column of `ollama list` (header skipped): `llama3.2:3b    a80c4f17acd5    2.0 GB    2 days ago`.
pub fn parse_list(out: &str) -> Vec<String> {
    out.lines()
        .skip_while(|l| !l.trim_start().starts_with("NAME"))
        .skip(1)
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// Installed version, or `None` when the command is missing or fails.
pub fn detect(command: &str) -> Option<String> {
    parse_version(&quiet(command, &["--version"])?)
}

/// Downloaded models; empty when Ollama is missing or its server is not reachable.
pub fn list_models(command: &str) -> Vec<String> {
    quiet(command, &["list"])
        .map(|out| parse_list(&out))
        .unwrap_or_default()
}

/// With a model that sees images, `ollama run` opens every path in the prompt that ends with one of
/// these, sends the file to the model, and fails when the path is not a valid one (`extractFileData`
/// in `cmd/interactive.go`, ollama v0.40.25). Prompts quote terminals and git, so a space after the
/// dot keeps such paths plain text.
pub fn without_image_paths(prompt: &str) -> String {
    const EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "wav"];
    let mut out = String::with_capacity(prompt.len());
    for (i, c) in prompt.char_indices() {
        out.push(c);
        let is_extension = |e: &&str| {
            let next = prompt.get(i + 1..i + 1 + e.len());
            next.is_some_and(|n| n.eq_ignore_ascii_case(e))
        };
        if c == '.' && EXTENSIONS.iter().any(is_extension) {
            out.push(' ');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_paths_become_plain_text() {
        let prompt = "Zapisano C:\\x\\ż ó.PNG, ./a.jpeg i https://x.y/?a=b.webp. Koniec.ą";
        assert_eq!(
            without_image_paths(prompt),
            "Zapisano C:\\x\\ż ó. PNG, ./a. jpeg i https://x.y/?a=b. webp. Koniec.ą"
        );
        assert_eq!(without_image_paths("src/a.rs v1.2."), "src/a.rs v1.2.");
    }

    #[test]
    fn version_lines() {
        assert_eq!(
            parse_version("ollama version is 0.5.7\n").as_deref(),
            Some("0.5.7")
        );
        let warn = "Warning: could not connect to a running Ollama instance\nWarning: client version is 0.6.0\n";
        assert_eq!(parse_version(warn).as_deref(), Some("0.6.0"));
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn list_models_from_table() {
        let out = "NAME            ID              SIZE      MODIFIED\n\
                   llama3.2:3b     a80c4f17acd5    2.0 GB    2 days ago\n\
                   qwen2.5-coder:7b  dae161e27b0e  4.7 GB    5 weeks ago\n";
        assert_eq!(parse_list(out), ["llama3.2:3b", "qwen2.5-coder:7b"]);
        assert!(parse_list("NAME ID SIZE MODIFIED\n").is_empty());
        assert!(parse_list("").is_empty());
    }

    #[test]
    fn missing_command() {
        assert_eq!(detect("definitely-not-ollama-xyz"), None);
        assert!(list_models("definitely-not-ollama-xyz").is_empty());
    }
}
