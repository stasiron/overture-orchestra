//! Terminal summaries and chat answers in the queue, without Ollama.

use super::answer::{AnswerJob, AnswerKind, LocalAnswer};
use super::fakes::{fixture, on, Fixture};
use super::job::Job;
use super::terminal::summarize_terminal;
use super::SummaryState;
use crate::config::local_model::LocalModelConfig;

fn answer(id: &str, prompt: &str) -> AnswerJob {
    AnswerJob::new(AnswerKind::Chat, id, "p", prompt.into(), &on())
}

fn summary(branch: &str) -> Job {
    Job {
        repo: "C:/repo".into(),
        branch: branch.into(),
        prompt: branch.into(),
        ..Default::default()
    }
}

fn answers(f: &Fixture) -> Vec<LocalAnswer> {
    f.sink.answers.lock().unwrap().clone()
}

#[test]
fn an_answer_goes_to_the_ui_and_only_its_tokens_to_history() {
    let f = fixture();
    let (pending, start) = f.queue.enqueue_answer(answer("q1", "secret question"));
    assert_eq!((pending.state, start), (SummaryState::Pending, true));
    assert!(f.queue.run_next() && !f.queue.run_next());
    let sent = answers(&f);
    assert_eq!(sent[0], pending);
    assert_eq!(
        (sent[1].id.as_str(), sent[1].state),
        ("q1", SummaryState::Done)
    );
    // A chat answer keeps its lines.
    assert_eq!(sent[1].text.as_deref(), Some("llama3.2:3b\nsays hi"));
    assert_eq!(sent[1].model.as_deref(), Some("llama3.2:3b"));

    let files = std::fs::read_dir(f._dir.path()).unwrap().count();
    assert_eq!(files, 0, "nothing is written, also no summaries.json");
    assert!(f.sink.views.lock().unwrap().is_empty());
    let records = f.sink.records.lock().unwrap();
    assert_eq!(
        (records.len(), records[0].title.as_str()),
        (1, "Local chat")
    );
    assert_eq!(records[0].input_tokens, Some(10));
    assert!(records[0].is_summary());
    let json = serde_json::to_string(&records[0]).unwrap();
    assert!(
        !json.contains("secret") && !json.contains("says hi"),
        "{json}"
    );
}

#[test]
fn an_error_is_told_once_and_does_not_block_the_next_try() {
    let f = fixture();
    f.queue.enqueue_answer(answer("q1", "fail"));
    f.queue.run_next();
    let last = answers(&f).pop().unwrap();
    assert_eq!(last.state, SummaryState::Error);
    assert_eq!(last.error.as_deref(), Some("No answer in 120 s"));
    assert!(last.text.is_none() && f.sink.records.lock().unwrap().is_empty());
    f.queue.enqueue_answer(answer("q1", "ok"));
    f.queue.run_next();
    assert_eq!(answers(&f).pop().unwrap().state, SummaryState::Done);
}

#[test]
fn answers_go_before_automatic_summaries_and_wait_once() {
    let f = fixture();
    f.queue.enqueue(summary("auto"), &on(), false);
    let (_, start) = f.queue.enqueue_answer(answer("a", "a"));
    assert!(!start, "one worker for summaries and answers");
    f.queue.enqueue(summary("click"), &on(), true);
    f.queue.enqueue_answer(answer("t", "old text"));
    // Asked again while it waits: the newer text, first of all.
    f.queue.enqueue_answer(answer("t", "new text"));
    while f.queue.run_next() {}
    let runs = f.runs.lock().unwrap();
    assert_eq!(*runs, ["new text", "a", "click", "auto"]);
}

#[test]
fn terminal_summary_needs_a_model_and_some_text() {
    let f = fixture();
    let ask = |cfg: &LocalModelConfig, text: &str| {
        summarize_terminal(&f.queue, cfg, "p", "s1", "PowerShell", text)
    };
    let off = ask(&LocalModelConfig::default(), "text").unwrap_err();
    assert_eq!(off, "Local model is off");
    assert_eq!(ask(&on(), " \n").unwrap_err(), "Nothing to summarize yet");
    assert!(answers(&f).is_empty());

    let pending = ask(&on(), "npm test\n12 passed").unwrap();
    assert_eq!(pending.id, "terminal:s1");
    let start = std::time::Instant::now();
    while answers(&f).len() < 2 {
        assert!(start.elapsed().as_secs() < 10, "worker did not finish");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // A summary is one line.
    let text = answers(&f)[1].text.clone();
    assert_eq!(text.as_deref(), Some("llama3.2:3b says hi"));
    assert!(f.runs.lock().unwrap()[0].contains("12 passed"));
    let title = f.sink.records.lock().unwrap()[0].title.clone();
    assert_eq!(title, "Summary: terminal");
}
