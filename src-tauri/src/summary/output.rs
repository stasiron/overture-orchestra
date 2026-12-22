//! What the UI shows of a model's answer.

use super::input::truncate_chars;

pub const MAX_SUMMARY_CHARS: usize = 600;

/// Words that end with a dot inside a sentence, also before a capital letter ("np. Git").
const ABBREVIATIONS: [&str; 6] = ["np.", "m.in.", "tzw.", "tj.", "e.g.", "i.e."];

/// Plain text on one line, without ANSI codes, at most `MAX_SUMMARY_CHARS` characters.
pub fn clean_output(raw: &str) -> String {
    let plain = strip_ansi_escapes::strip_str(raw);
    let one_line = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    cut_at_sentence(&one_line, MAX_SUMMARY_CHARS)
}

/// Whether a sentence ends between `before` and `after` (the texts around one space).
fn is_sentence_end(before: &str, after: &str) -> bool {
    let word = before.rsplit(' ').next().unwrap_or(before);
    let bare = word.trim_end_matches(['"', '\'', ')', '”', '’', '»', '*']);
    bare.ends_with(['.', '!', '?', '…'])
        && !ABBREVIATIONS.contains(&bare.trim_start_matches('(').to_lowercase().as_str())
        && !after.starts_with(char::is_lowercase)
}

/// `text` (words separated by single spaces) up to its last full sentence within `max` characters;
/// without one, up to the last whole word and "…".
fn cut_at_sentence(text: &str, max: usize) -> String {
    let Some((limit, _)) = text.char_indices().nth(max) else {
        return text.to_string();
    };
    let spaces = || text.match_indices(' ').map(|(i, _)| i);
    if let Some(end) = spaces()
        .take_while(|&i| i <= limit)
        .filter(|&i| is_sentence_end(&text[..i], &text[i + 1..]))
        .last()
    {
        return text[..end].to_string();
    }
    // One character is left for the "…".
    let limit = text.char_indices().nth(max - 1).map_or(0, |(i, _)| i);
    match spaces().take_while(|&i| i <= limit).last() {
        Some(end) => format!("{}…", text[..end].trim_end_matches([',', ';', ':'])),
        None => truncate_chars(text, max),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_plain_one_line() {
        let raw = "\u{1b}[1mGałąź\u{1b}[0m dodaje\n\n  przycisk.  \n";
        assert_eq!(clean_output(raw), "Gałąź dodaje przycisk.");
        assert_eq!(clean_output(" \n "), "");
        let exact = "ł".repeat(MAX_SUMMARY_CHARS);
        assert_eq!(clean_output(&exact), exact);
    }

    #[test]
    fn long_text_ends_with_a_full_sentence() {
        let long = format!("Dodano „Zapisz”. (Działa!) Potem {}", "słowo ".repeat(200));
        assert_eq!(clean_output(&long), "Dodano „Zapisz”. (Działa!)");
        // The sentence may end exactly at the limit.
        assert_eq!(cut_at_sentence("Raz. Dwa. Trzy.", 9), "Raz. Dwa.");
        assert_eq!(cut_at_sentence("Raz. Dwa. Trzy.", 8), "Raz.");
        // Dots inside a sentence do not end it.
        let dots = "Jest. Plik v1.2 itd. oraz np. Git i reszta";
        assert_eq!(cut_at_sentence(dots, 36), "Jest.");
    }

    #[test]
    fn without_a_sentence_it_ends_with_a_whole_word() {
        let cut = clean_output(&"słowo ".repeat(200));
        assert!(cut.ends_with("słowo…"), "{cut}");
        assert!(cut.chars().count() <= MAX_SUMMARY_CHARS);
        assert_eq!(cut_at_sentence("raz, dwa trzy", 7), "raz…");
        assert_eq!(cut_at_sentence("raz dwa trzy", 8), "raz dwa…");
        assert_eq!(cut_at_sentence(&"ą".repeat(20), 5), "ąąąą…");
    }
}
