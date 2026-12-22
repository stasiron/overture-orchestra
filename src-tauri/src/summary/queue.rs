//! One model run at a time, also for `answer.rs`, without duplicates (order: `queue_state.rs`); nothing when off.

use std::sync::{Arc, Mutex, MutexGuard};

use super::cache::SummaryCache;
use super::job::{Job, Work};
use super::queue_state::State;
use super::runner::{ModelRunner, RunOutput};
use super::{SummarySink, SummaryState, SummaryView};
use crate::config::local_model::LocalModelConfig;

pub struct SummaryQueue {
    state: Mutex<State>,
    cache: SummaryCache,
    runner: Box<dyn ModelRunner>,
    pub(super) sink: Arc<dyn SummarySink>,
    now_ms: fn() -> u64,
}

/// Summaries are made only when turned on and a model is chosen.
pub fn is_on(cfg: &LocalModelConfig) -> bool {
    cfg.enabled && !cfg.summary_model.trim().is_empty()
}

impl SummaryQueue {
    pub fn new(
        cache: SummaryCache,
        runner: Box<dyn ModelRunner>,
        sink: Arc<dyn SummarySink>,
        now_ms: fn() -> u64,
    ) -> Self {
        Self {
            state: Mutex::new(State::default()),
            cache,
            runner,
            sink,
            now_ms,
        }
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// What the UI shows for this branch head or commit now.
    pub fn view(&self, repo: &str, branch: &str, head: &str) -> SummaryView {
        self.lock().view(&self.cache, repo, branch, head)
    }

    /// The view when `job` needs no run: summaries are off, it is already queued or running (a click
    /// then moves it to the front), or (without `force`) it has a summary or an error.
    fn settled_in(
        &self,
        s: &mut State,
        job: &Job,
        cfg: &LocalModelConfig,
        force: bool,
    ) -> Option<SummaryView> {
        let now = s.view(&self.cache, &job.repo, &job.branch, &job.head_sha);
        let wanted = match now.state {
            _ if !is_on(cfg) => false,
            SummaryState::None => true,
            SummaryState::Done | SummaryState::Error => force,
            SummaryState::Pending => {
                if job.clicked || force {
                    s.move_to_front(&job.key());
                }
                false
            }
        };
        (!wanted).then_some(now)
    }

    /// Like `settled_in`, before the prompt of `job` is built.
    pub fn settled(&self, job: &Job, cfg: &LocalModelConfig, force: bool) -> Option<SummaryView> {
        self.settled_in(&mut self.lock(), job, cfg, force)
    }

    /// Queues `job` unless it is settled; `force` ("Summarize again") is always a click.
    /// Returns the view and whether a worker thread must be started.
    pub fn enqueue(
        &self,
        mut job: Job,
        cfg: &LocalModelConfig,
        force: bool,
    ) -> (SummaryView, bool) {
        let mut s = self.lock();
        if let Some(now) = self.settled_in(&mut s, &job, cfg, force) {
            return (now, false);
        }
        job.clicked |= force;
        job.command = cfg.command.clone();
        job.model = cfg.summary_model.trim().to_string();
        s.errors.remove(&job.key());
        s.push(Work::Summary(job.clone()));
        let start = !s.worker;
        s.worker = true;
        let view = s.view(&self.cache, &job.repo, &job.branch, &job.head_sha);
        drop(s);
        self.sink.updated(&view);
        (view, start)
    }

    /// Like `enqueue`, and starts the worker thread when none is running.
    pub fn request(self: &Arc<Self>, job: Job, cfg: &LocalModelConfig, force: bool) -> SummaryView {
        let (view, start) = self.enqueue(job, cfg, force);
        if start {
            self.start_worker();
        }
        view
    }

    pub(super) fn start_worker(self: &Arc<Self>) {
        let me = Arc::clone(self);
        std::thread::spawn(move || while me.run_next() {});
    }

    /// Runs the next queued work. `false` when the queue was empty (the worker then stops).
    pub fn run_next(&self) -> bool {
        let Some(work) = self.lock().start_next() else {
            return false;
        };
        let (result, now) = (work.run(self.runner.as_ref()), (self.now_ms)());
        match work {
            Work::Summary(job) => self.finish(job, result, now),
            Work::Answer(job) => self.finish_answer(job, result, now),
        }
        true
    }

    fn finish(&self, job: Job, result: Result<RunOutput, String>, now: u64) {
        if let Ok(out) = &result {
            // A failed write only loses the summary after a restart.
            let _ = self.cache.put(job.entry(out, now));
            self.sink.record(&job.record(out, now));
        }
        let mut s = self.lock();
        s.running = None;
        if let Err(e) = result {
            s.errors.insert(job.key(), e);
        }
        let view = s.view(&self.cache, &job.repo, &job.branch, &job.head_sha);
        drop(s);
        self.sink.updated(&view);
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
