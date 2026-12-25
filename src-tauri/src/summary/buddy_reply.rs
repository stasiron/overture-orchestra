//! The robot's answer as the model wrote it: the text for the person and the place it points at.

use super::output::clean_chat;

/// The id of a `PLACE: <id>` line, also when the model decorates it.
fn place_line(line: &str) -> Option<&str> {
    let decoration = |c: char| c.is_whitespace() || "*`_\"'<>.".contains(c);
    let line = line.trim_matches(decoration);
    let head = line.get(..6)?;
    head.eq_ignore_ascii_case("PLACE:")
        .then(|| line[6..].trim_matches(decoration))
}

/// The answer without its `PLACE:` lines, and the first place of them that is in `ids`.
pub fn split_place(raw: &str, ids: &[String]) -> (String, Option<String>) {
    let plain = strip_ansi_escapes::strip_str(raw.replace('\t', "    "));
    let mut place = None;
    let text: Vec<&str> = plain
        .lines()
        .filter(|line| {
            let Some(id) = place_line(line) else {
                return true;
            };
            place = place
                .take()
                .or_else(|| ids.iter().find(|i| *i == id).cloned());
            false
        })
        .collect();
    (clean_chat(&text.join("\n")), place)
}
