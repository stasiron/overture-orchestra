//! What an answer of `answer.rs` is for: its History title and how its text is cleaned.

use super::output::{clean_chat, clean_output};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnswerKind {
    Terminal,
    Chat,
    /// A question to the robot of the educational mode (`buddy.rs`).
    Buddy,
}

impl AnswerKind {
    pub(super) fn title(self) -> &'static str {
        match self {
            AnswerKind::Terminal => "Summary: terminal",
            AnswerKind::Chat => "Local chat",
            AnswerKind::Buddy => "Buddy chat",
        }
    }

    pub fn clean(self, raw: &str) -> String {
        match self {
            AnswerKind::Terminal => clean_output(raw),
            AnswerKind::Chat => clean_chat(raw),
            // Cut only after the `PLACE:` line is taken out (`buddy::split_place`).
            AnswerKind::Buddy => raw.trim().to_string(),
        }
    }
}
