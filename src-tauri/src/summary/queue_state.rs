//! What waits, what runs and what failed. Clicked jobs go before automatic ones, in click order;
//! a waiting job clicked again goes to the very front.

use std::collections::{HashMap, VecDeque};

use super::cache::{key, SummaryCache};
use super::job::Job;
use super::{SummaryState, SummaryView};

#[derive(Default)]
pub struct State {
    pending: VecDeque<Job>,
    pub running: Option<String>,
    /// A worker thread is alive (or about to be started).
    pub worker: bool,
    pub errors: HashMap<String, String>,
}

impl State {
    fn is_pending(&self, key: &str) -> bool {
        self.running.as_deref() == Some(key) || self.pending.iter().any(|j| j.key() == key)
    }

    /// What the UI shows for this branch head or commit now.
    pub fn view(&self, cache: &SummaryCache, repo: &str, branch: &str, head: &str) -> SummaryView {
        let k = key(repo, branch, head);
        let mut v = SummaryView::new(repo, branch, head);
        if self.is_pending(&k) {
            v.state = SummaryState::Pending;
        } else if let Some(e) = self.errors.get(&k) {
            v.state = SummaryState::Error;
            v.error = Some(e.clone());
        } else if let Some(entry) = cache.get(repo, branch, head) {
            v.state = SummaryState::Done;
            v.text = Some(entry.text);
            v.model = Some(entry.model);
        }
        v
    }

    pub fn push(&mut self, job: Job) {
        let automatic = self.pending.iter().position(|j| !j.clicked);
        let at = automatic
            .filter(|_| job.clicked)
            .unwrap_or(self.pending.len());
        self.pending.insert(at, job);
    }

    /// A click on a job that may already wait; a running or unknown one is left alone.
    pub fn move_to_front(&mut self, key: &str) {
        let at = self.pending.iter().position(|j| j.key() == key);
        if let Some(mut job) = at.and_then(|i| self.pending.remove(i)) {
            job.clicked = true;
            self.pending.push_front(job);
        }
    }

    /// The next job, now running; without one the worker is marked as stopped.
    pub fn start_next(&mut self) -> Option<Job> {
        let job = self.pending.pop_front();
        self.running = job.as_ref().map(Job::key);
        self.worker = job.is_some();
        job
    }
}
