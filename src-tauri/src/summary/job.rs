//! One branch or commit to summarize, and what its result becomes: a cache entry and a History record.

use super::cache::{key, SummaryEntry};
use super::runner::RunOutput;
use crate::history::HistoryRecord;

/// `prompt` is already built (`input.rs`, `commit.rs`); `command` and `model` come from the settings.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Job {
    pub project_id: String,
    pub plan_id: Option<String>,
    pub step: Option<u32>,
    /// The repository folder (absolute path).
    pub repo: String,
    /// "" = `head_sha` is a single commit or merge, not a branch head.
    pub branch: String,
    pub head_sha: String,
    pub prompt: String,
    pub command: String,
    pub model: String,
    /// A person clicked for it, so it goes before automatic summaries.
    pub clicked: bool,
}

impl Job {
    pub fn key(&self) -> String {
        key(&self.repo, &self.branch, &self.head_sha)
    }

    /// What was summarized, as History names it.
    fn label(&self) -> String {
        if self.branch.is_empty() {
            format!(
                "commit {}",
                self.head_sha.chars().take(7).collect::<String>()
            )
        } else {
            self.branch.clone()
        }
    }

    pub fn entry(&self, out: &RunOutput, now_ms: u64) -> SummaryEntry {
        SummaryEntry {
            repo: self.repo.clone(),
            branch: self.branch.clone(),
            head_sha: self.head_sha.clone(),
            text: out.text.clone(),
            model: self.model.clone(),
            created_ms: now_ms,
        }
    }

    /// The local model's tokens for History (None when Ollama did not print them).
    pub fn record(&self, out: &RunOutput, now_ms: u64) -> HistoryRecord {
        let mut r = HistoryRecord::summary(&self.project_id, &self.label(), &self.model, now_ms);
        r.plan_id = self.plan_id.clone();
        r.step = self.step;
        r.cwd = Some(self.repo.clone());
        r.input_tokens = out.input_tokens;
        r.output_tokens = out.output_tokens;
        r
    }
}
