use super::*;
use crate::summary::fakes::{fixture, on};

fn job(branch: &str, prompt: &str) -> Job {
    Job {
        project_id: "p".into(),
        repo: "C:/repo".into(),
        branch: branch.into(),
        head_sha: "abc".into(),
        prompt: prompt.into(),
        ..Default::default()
    }
}

#[test]
fn nothing_when_off_or_without_a_model() {
    let f = fixture();
    let off = LocalModelConfig::default();
    let no_model = LocalModelConfig {
        enabled: true,
        ..Default::default()
    };
    for cfg in [off, no_model] {
        let (v, start) = f.queue.enqueue(job("b", "p"), &cfg, true);
        assert_eq!((v.state, start), (SummaryState::None, false));
    }
    assert!(!f.queue.run_next());
    assert!(f.runs.lock().unwrap().is_empty());
    assert!(f.sink.views.lock().unwrap().is_empty());
}

#[test]
fn duplicates_are_queued_once_and_run_one_at_a_time() {
    let f = fixture();
    let (v, start) = f.queue.enqueue(job("b", "p1"), &on(), false);
    assert_eq!((v.state, start), (SummaryState::Pending, true));
    let (v, start) = f.queue.enqueue(job("b", "p2"), &on(), true);
    assert_eq!((v.state, start), (SummaryState::Pending, false));
    let (_, start) = f.queue.enqueue(job("c", "p3"), &on(), false);
    assert!(!start, "a worker is already running");
    assert!(f.queue.run_next() && f.queue.run_next());
    assert!(!f.queue.run_next());
    assert_eq!(*f.runs.lock().unwrap(), ["p1", "p3"]);

    let done = f.queue.view("C:/repo", "b", "abc");
    assert_eq!(done.state, SummaryState::Done);
    assert_eq!(done.text.as_deref(), Some("llama3.2:3b says hi"));
    let records = f.sink.records.lock().unwrap();
    assert_eq!(records.len(), 2);
    assert!(records[0].is_summary());
    assert_eq!(records[0].model.as_deref(), Some("llama3.2:3b"));
    assert_eq!(
        (records[0].input_tokens, records[0].output_tokens),
        (Some(10), Some(3))
    );
}

#[test]
fn cached_summary_is_kept_unless_forced() {
    let f = fixture();
    f.queue.enqueue(job("b", "p1"), &on(), false);
    f.queue.run_next();
    let (v, _) = f.queue.enqueue(job("b", "p2"), &on(), false);
    assert_eq!(v.state, SummaryState::Done);
    assert!(!f.queue.run_next());
    let (v, _) = f.queue.enqueue(job("b", "p3"), &on(), true);
    assert_eq!(v.state, SummaryState::Pending);
    f.queue.run_next();
    assert_eq!(*f.runs.lock().unwrap(), ["p1", "p3"]);
}

#[test]
fn errors_are_shown_and_retried_on_force() {
    let f = fixture();
    f.queue.enqueue(job("b", "fail"), &on(), false);
    f.queue.run_next();
    let v = f.queue.view("C:/repo", "b", "abc");
    assert_eq!(v.state, SummaryState::Error);
    assert_eq!(v.error.as_deref(), Some("No answer in 120 s"));
    assert!(f.sink.records.lock().unwrap().is_empty());
    let (v, _) = f.queue.enqueue(job("b", "fail"), &on(), false);
    assert_eq!(
        v.state,
        SummaryState::Error,
        "no retry loop without a click"
    );
    let (v, _) = f.queue.enqueue(job("b", "ok now"), &on(), true);
    assert_eq!(v.state, SummaryState::Pending);
    f.queue.run_next();
    assert_eq!(
        f.queue.view("C:/repo", "b", "abc").state,
        SummaryState::Done
    );
    let last = f.sink.views.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last.state, SummaryState::Done);
}

#[test]
fn clicks_run_before_automatic_summaries() {
    let f = fixture();
    let clicked = |branch: &str, prompt: &str| Job {
        clicked: true,
        ..job(branch, prompt)
    };
    f.queue.enqueue(job("a", "auto a"), &on(), false);
    f.queue.enqueue(job("b", "auto b"), &on(), false);
    f.queue.enqueue(clicked("c", "click c"), &on(), false);
    f.queue.enqueue(clicked("d", "click d"), &on(), false);
    f.queue.enqueue(job("e", "again e"), &on(), true);
    // Clicked while it waits: first of all, and still only once.
    let (v, _) = f.queue.enqueue(job("b", "again b"), &on(), true);
    assert_eq!(v.state, SummaryState::Pending);
    while f.queue.run_next() {}
    assert_eq!(
        *f.runs.lock().unwrap(),
        ["auto b", "click c", "click d", "again e", "auto a"]
    );
}
