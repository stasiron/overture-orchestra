//! Answers that live only in the UI: a terminal's summary and chat. They wait in the same queue as summaries,
//! but their text is never kept here or written to disk; History gets only a general title, tokens and model.

use std::sync::Arc;

use serde::Serialize;

use super::job::Work;
use super::output::{clean_chat, clean_output};
use super::queue::{is_on, SummaryQueue};
use super::runner::RunOutput;
use super::SummaryState;
use crate::config::local_model::LocalModelConfig;
use crate::history::HistoryRecord;

/// Event with a `LocalAnswer` whenever one is queued, done or failed.
pub const ANSWER_EVENT: &str = "local-answer";

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalAnswer {
    /// `terminal:<sessionId>`, or the id the UI gave to a chat question.
    pub id: String,
    /// Never `none`.
    pub state: SummaryState,
    pub text: Option<String>,
    pub model: Option<String>,
    /// Short English text when `state` is `error`.
    pub error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnswerKind {
    Terminal,
    Chat,
}

impl AnswerKind {
    fn title(self) -> &'static str {
        match self {
            AnswerKind::Terminal => "Summary: terminal",
            AnswerKind::Chat => "Local chat",
        }
    }

    pub fn clean(self, raw: &str) -> String {
        match self {
            AnswerKind::Terminal => clean_output(raw),
            AnswerKind::Chat => clean_chat(raw),
        }
    }
}

/// No `Debug`: the prompt quotes the person's terminal or chat and must not reach a log.
pub struct AnswerJob {
    pub id: String,
    pub project_id: String,
    pub kind: AnswerKind,
    pub prompt: String,
    pub command: String,
    pub model: String,
}

impl AnswerJob {
    pub fn new(
        kind: AnswerKind,
        id: &str,
        project_id: &str,
        prompt: String,
        cfg: &LocalModelConfig,
    ) -> Self {
        Self {
            id: id.into(),
            project_id: project_id.into(),
            kind,
            prompt,
            command: cfg.command.clone(),
            model: cfg.summary_model.trim().into(),
        }
    }

    /// Never equal to a summary's key, which starts with a folder.
    pub fn key(&self) -> String {
        format!("answer|{}", self.id)
    }
}

/// The error of every answer when the local model is turned off or not chosen.
pub fn check_on(cfg: &LocalModelConfig) -> Result<(), &'static str> {
    is_on(cfg).then_some(()).ok_or("Local model is off")
}

impl SummaryQueue {
    /// Queues `job`. Returns the pending answer and whether a worker thread must be started.
    pub fn enqueue_answer(&self, job: AnswerJob) -> (LocalAnswer, bool) {
        let pending = LocalAnswer {
            id: job.id.clone(),
            state: SummaryState::Pending,
            ..Default::default()
        };
        let mut s = self.lock();
        s.push_newest(Work::Answer(job));
        let start = !s.worker;
        s.worker = true;
        drop(s);
        self.sink.answered(&pending);
        (pending, start)
    }

    /// Like `enqueue_answer`, and starts the worker thread when none is running.
    pub fn ask(self: &Arc<Self>, job: AnswerJob) -> LocalAnswer {
        let (pending, start) = self.enqueue_answer(job);
        if start {
            self.start_worker();
        }
        pending
    }

    pub(super) fn finish_answer(
        &self,
        job: AnswerJob,
        result: Result<RunOutput, String>,
        now_ms: u64,
    ) {
        self.lock().running = None;
        let mut answer = LocalAnswer {
            id: job.id,
            ..Default::default()
        };
        match result {
            Ok(out) => {
                let title = job.kind.title();
                let mut r = HistoryRecord::local_model(&job.project_id, title, &job.model, now_ms);
                r.input_tokens = out.input_tokens;
                r.output_tokens = out.output_tokens;
                self.sink.record(&r);
                answer.state = SummaryState::Done;
                answer.text = Some(out.text);
                answer.model = Some(job.model);
            }
            Err(e) => {
                answer.state = SummaryState::Error;
                answer.error = Some(e);
            }
        }
        self.sink.answered(&answer);
    }
}
