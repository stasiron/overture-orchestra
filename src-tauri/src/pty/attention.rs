use std::sync::OnceLock;

use regex::Regex;

/// Raw characters kept before stripping ANSI (escape codes take room).
const RAW_TAIL_CHARS: usize = 8000;
const TAIL_CHARS: usize = 4000;
const PROMPT_WINDOW_CHARS: usize = 600;
const PROMPT_SILENCE_MS: u64 = 2500;
const LONG_SILENCE_MS: u64 = 20000;

fn prompt_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(\(y/n\)|do you want|\ballow\b|approve|continue\?|press enter|enter (to )?confirm|waiting for (your )?input)|❯\s*\d\.",
        )
        .unwrap_or_else(|_| unreachable!("static regex is valid"))
    })
}

/// Heuristic: has the program stopped and asked the human something?
#[derive(Default)]
pub struct AttentionDetector {
    raw_tail: String,
    last_output_ms: Option<u64>,
}

fn last_chars(s: &str, n: usize) -> &str {
    match s.char_indices().rev().nth(n.saturating_sub(1)) {
        Some((i, _)) if n > 0 => &s[i..],
        _ => s,
    }
}

impl AttentionDetector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_output(&mut self, text: &str, now_ms: u64) {
        self.raw_tail.push_str(text);
        if self.raw_tail.len() > RAW_TAIL_CHARS * 2 {
            self.raw_tail = last_chars(&self.raw_tail, RAW_TAIL_CHARS).to_string();
        }
        self.last_output_ms = Some(now_ms);
    }

    pub fn last_output_ms(&self) -> Option<u64> {
        self.last_output_ms
    }

    /// Last 4000 characters of output without ANSI escape sequences.
    pub fn tail(&self) -> String {
        let raw = last_chars(&self.raw_tail, RAW_TAIL_CHARS);
        let clean = strip_ansi_escapes::strip_str(raw);
        last_chars(&clean, TAIL_CHARS).to_string()
    }

    pub fn is_waiting(&self, now_ms: u64) -> bool {
        let Some(last) = self.last_output_ms else {
            return false;
        };
        let silence = now_ms.saturating_sub(last);
        if silence < PROMPT_SILENCE_MS {
            return false;
        }
        let tail = self.tail();
        if prompt_re().is_match(last_chars(&tail, PROMPT_WINDOW_CHARS)) {
            return true;
        }
        silence >= LONG_SILENCE_MS && ends_like_question(&tail)
    }
}

fn ends_like_question(tail: &str) -> bool {
    tail.lines()
        .map(str::trim_end)
        .rfind(|l| !l.trim().is_empty())
        .is_some_and(|l| l.ends_with('?') || l.ends_with('>') || l.ends_with('❯'))
}

#[cfg(test)]
#[path = "attention_tests.rs"]
mod tests;
