//! Short summaries from a small local model (Ollama): branches (git and the plan step), and after a click
//! single commits and merges (also pieces of their changed code), the text of a terminal, and chat answers.
//! The result is shown to the human in the UI and never sent to an agent or the network; terminal text and
//! chat are never written to disk (`answer.rs`); Ollama's cloud models are refused (`runner.rs`).

pub mod answer;
mod answer_kind;
#[cfg(test)]
mod answer_tests;
pub mod buddy;
mod buddy_reply;
#[cfg(test)]
mod buddy_tests;
pub mod cache;
pub mod catalog;
pub mod chat;
pub mod chat_context;
#[cfg(test)]
mod chat_tests;
pub mod commit;
#[cfg(test)]
mod fakes;
pub mod input;
#[cfg(test)]
mod input_tests;
pub mod job;
pub mod model_info;
pub mod ollama;
mod ollama_host;
pub mod output;
pub mod queue;
mod queue_state;
pub mod request;
pub mod roles;
pub mod runner;
pub mod terminal;

use std::path::Path;
use std::sync::Arc;

use serde::Serialize;

use crate::history::HistoryRecord;

/// Event with a `SummaryView` whenever a summary changes state.
pub const UPDATED_EVENT: &str = "summary-updated";

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SummaryState {
    /// No summary, none queued (or summaries are off).
    #[default]
    None,
    /// Queued or being made ("Summarizing…").
    Pending,
    Done,
    Error,
}

/// One branch head or commit as the UI shows it.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SummaryView {
    /// The repository folder (absolute path).
    pub repo: String,
    /// "" = `head_sha` is a single commit or merge.
    pub branch: String,
    pub head_sha: String,
    pub state: SummaryState,
    pub text: Option<String>,
    pub model: Option<String>,
    /// Short English text when `state` is `error`.
    pub error: Option<String>,
}

impl SummaryView {
    pub fn new(repo: &str, branch: &str, head_sha: &str) -> Self {
        Self {
            repo: repo.into(),
            branch: branch.into(),
            head_sha: head_sha.into(),
            ..Default::default()
        }
    }
}

/// Where the queue reports: the UI events and the History record (tokens of the local model).
pub trait SummarySink: Send + Sync {
    fn updated(&self, view: &SummaryView);
    fn answered(&self, answer: &answer::LocalAnswer);
    fn record(&self, record: &HistoryRecord);
}

/// The queue with `summaries.json` in `data_dir` and Ollama as the runner.
pub fn open(data_dir: &Path, sink: Arc<dyn SummarySink>) -> Arc<queue::SummaryQueue> {
    let cache = cache::SummaryCache::load(data_dir.join(cache::FILE));
    Arc::new(queue::SummaryQueue::new(
        cache,
        Box::new(runner::OllamaRunner),
        sink,
        crate::pty::now_ms,
    ))
}
