//! Test doubles for the summary queue: a runner that answers at once and a sink that remembers.

use std::sync::{Arc, Mutex};

use super::answer::LocalAnswer;
use super::cache::SummaryCache;
use super::queue::SummaryQueue;
use super::runner::{ModelRunner, RunOutput};
use super::{SummarySink, SummaryView};
use crate::config::local_model::LocalModelConfig;
use crate::history::HistoryRecord;

/// Answers every prompt; fails when the prompt contains "fail". Counts its runs.
pub struct FakeRunner(pub Arc<Mutex<Vec<String>>>);

impl ModelRunner for FakeRunner {
    fn run(&self, _command: &str, model: &str, prompt: &str) -> Result<RunOutput, String> {
        self.0.lock().unwrap().push(prompt.to_string());
        if prompt.contains("fail") {
            return Err("No answer in 120 s".into());
        }
        Ok(RunOutput {
            text: format!("{model}\nsays hi\n"),
            input_tokens: Some(10),
            output_tokens: Some(3),
        })
    }
}

#[derive(Default)]
pub struct FakeSink {
    pub views: Mutex<Vec<SummaryView>>,
    pub answers: Mutex<Vec<LocalAnswer>>,
    pub records: Mutex<Vec<HistoryRecord>>,
}

impl SummarySink for FakeSink {
    fn updated(&self, view: &SummaryView) {
        self.views.lock().unwrap().push(view.clone());
    }
    fn answered(&self, answer: &LocalAnswer) {
        self.answers.lock().unwrap().push(answer.clone());
    }
    fn record(&self, record: &HistoryRecord) {
        self.records.lock().unwrap().push(record.clone());
    }
}

pub struct Fixture {
    pub _dir: tempfile::TempDir,
    pub queue: Arc<SummaryQueue>,
    pub runs: Arc<Mutex<Vec<String>>>,
    pub sink: Arc<FakeSink>,
}

pub fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let runs = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::new(FakeSink::default());
    let cache = SummaryCache::load(dir.path().join("summaries.json"));
    let queue = SummaryQueue::new(
        cache,
        Box::new(FakeRunner(runs.clone())),
        sink.clone(),
        || 7,
    );
    Fixture {
        _dir: dir,
        queue: Arc::new(queue),
        runs,
        sink,
    }
}

pub fn on() -> LocalModelConfig {
    LocalModelConfig {
        enabled: true,
        summary_model: "llama3.2:3b".into(),
        ..Default::default()
    }
}
