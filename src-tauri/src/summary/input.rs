//! What the small model is given: the plan step and what the branch changed in git. Nothing else.

use std::path::Path;

use crate::git::commits::{branch_commits, diff_stat};
use crate::git::GitError;

pub const MAX_PROMPT_CHARS: usize = 6000;
const MAX_FILES: usize = 60;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SummaryInput {
    pub step_title: String,
    pub step_task: String,
    /// Commit subjects, oldest first.
    pub commits: Vec<String>,
    pub files: Vec<String>,
}

/// Step text from the plan plus `base..branch` from git.
pub fn collect(
    repo: &Path,
    base: &str,
    branch: &str,
    step_title: &str,
    step_task: &str,
) -> Result<SummaryInput, GitError> {
    let mut commits: Vec<String> = branch_commits(repo, Some(base), branch)?
        .into_iter()
        .map(|c| c.subject)
        .collect();
    commits.reverse();
    let files = diff_stat(repo, base, branch)?
        .files
        .into_iter()
        .map(|f| f.path)
        .collect();
    Ok(SummaryInput {
        step_title: step_title.into(),
        step_task: step_task.into(),
        commits,
        files,
    })
}

/// At most `max` characters including the closing "…".
pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let keep: String = s.chars().take(max.saturating_sub(1)).collect();
    if max == 0 {
        keep
    } else {
        format!("{keep}…")
    }
}

/// Prompt in plain text, at most `MAX_PROMPT_CHARS` characters. The step task is shortened first,
/// so the instruction, commits and files survive.
pub fn build_prompt(input: &SummaryInput, language: &str) -> String {
    let head = format!(
        "Summarize this git branch for a person who does not read code. Write in {language}, \
         in simple words, at most 3 sentences, no lists, no code.\n\nStep: {}\n",
        input.step_title
    );
    let mut tail = String::from("\nCommits (oldest first):\n");
    for c in &input.commits {
        tail.push_str(&format!("- {c}\n"));
    }
    tail.push_str("\nChanged files:\n");
    for f in input.files.iter().take(MAX_FILES) {
        tail.push_str(&format!("- {f}\n"));
    }
    if input.files.len() > MAX_FILES {
        tail.push_str(&format!("- … and {} more\n", input.files.len() - MAX_FILES));
    }
    let task_label = "\nTask description:\n";
    let used = head.chars().count() + task_label.chars().count() + tail.chars().count();
    let room = MAX_PROMPT_CHARS.saturating_sub(used + 1);
    let prompt = format!(
        "{head}{task_label}{}\n{tail}",
        truncate_chars(&input.step_task, room)
    );
    truncate_chars(&prompt, MAX_PROMPT_CHARS)
}
