//! One summary at a time, in request order, without duplicates; nothing when summaries are off.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use super::cache::{key, SummaryCache};
use super::job::Job;
use super::runner::ModelRunner;
use super::{SummarySink, SummaryState, SummaryView};
use crate::config::local_model::LocalModelConfig;

#[derive(Default)]
struct State {
    pending: VecDeque<Job>,
    running: Option<String>,
    worker: bool,
    errors: HashMap<String, String>,
}

pub struct SummaryQueue {
    state: Mutex<State>,
    cache: SummaryCache,
    runner: Box<dyn ModelRunner>,
    sink: Arc<dyn SummarySink>,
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

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn view_in(&self, s: &State, repo: &str, branch: &str, head: &str) -> SummaryView {
        let k = key(repo, branch, head);
        let mut v = SummaryView::new(repo, branch, head);
        if s.running.as_deref() == Some(k.as_str()) || s.pending.iter().any(|j| j.key() == k) {
            v.state = SummaryState::Pending;
        } else if let Some(e) = s.errors.get(&k) {
            v.state = SummaryState::Error;
            v.error = Some(e.clone());
        } else if let Some(entry) = self.cache.get(repo, branch, head) {
            v.state = SummaryState::Done;
            v.text = Some(entry.text);
            v.model = Some(entry.model);
        }
        v
    }

    /// What the UI shows for this branch head now.
    pub fn view(&self, repo: &str, branch: &str, head: &str) -> SummaryView {
        self.view_in(&self.lock(), repo, branch, head)
    }

    /// Queues `job` unless summaries are off, it is already queued or running, or (without `force`)
    /// it has a summary or an error. Returns the view and whether a worker thread must be started.
    pub fn enqueue(
        &self,
        mut job: Job,
        cfg: &LocalModelConfig,
        force: bool,
    ) -> (SummaryView, bool) {
        let mut s = self.lock();
        let now = self.view_in(&s, &job.repo, &job.branch, &job.head_sha);
        let skip = match now.state {
            SummaryState::Pending => true,
            SummaryState::Done | SummaryState::Error => !force,
            SummaryState::None => false,
        };
        if !is_on(cfg) || skip {
            return (now, false);
        }
        job.command = cfg.command.clone();
        job.model = cfg.summary_model.trim().to_string();
        s.errors.remove(&job.key());
        s.pending.push_back(job.clone());
        let start = !s.worker;
        s.worker = true;
        let view = self.view_in(&s, &job.repo, &job.branch, &job.head_sha);
        drop(s);
        self.sink.updated(&view);
        (view, start)
    }

    /// Like `enqueue`, and starts the worker thread when none is running.
    pub fn request(self: &Arc<Self>, job: Job, cfg: &LocalModelConfig, force: bool) -> SummaryView {
        let (view, start) = self.enqueue(job, cfg, force);
        if start {
            let me = Arc::clone(self);
            std::thread::spawn(move || while me.run_next() {});
        }
        view
    }

    /// Runs the oldest queued job. `false` when the queue was empty (the worker then stops).
    pub fn run_next(&self) -> bool {
        let job = {
            let mut s = self.lock();
            let Some(job) = s.pending.pop_front() else {
                s.worker = false;
                return false;
            };
            s.running = Some(job.key());
            job
        };
        let result = self.runner.run(&job.command, &job.model, &job.prompt);
        let now = (self.now_ms)();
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
        let view = self.view_in(&s, &job.repo, &job.branch, &job.head_sha);
        drop(s);
        self.sink.updated(&view);
        true
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
