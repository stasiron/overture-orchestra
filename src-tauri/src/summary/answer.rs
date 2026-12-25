//! Answers the UI waits for: a terminal's summary, chat and the robot. They wait in the same queue as summaries,
//! but their text is never kept here or written to disk; History gets only a general title, tokens and model.

use std::sync::Arc;

use serde::Serialize;

pub use super::answer_kind::AnswerKind;
use super::buddy_reply::split_place;
use super::job::Work;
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
    /// The place in the app the robot points at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
}

/// No `Debug`: the prompt quotes the person's terminal or chat and must not reach a log.
pub struct AnswerJob {
    pub id: String,
    pub project_id: String,
    pub kind: AnswerKind,
    pub prompt: String,
    pub command: String,
    pub model: String,
    /// The place ids a robot's answer may name.
    pub places: Vec<String>,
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
            places: Vec::new(),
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
        let result = result.and_then(|mut out| {
            if job.kind == AnswerKind::Buddy {
                (out.text, answer.place) = split_place(&out.text, &job.places);
                if out.text.is_empty() {
                    answer.place = None;
                    return Err("The model returned no text".into());
                }
            }
            Ok(out)
        });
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
