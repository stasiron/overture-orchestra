use super::*;

fn rec(
    ts: u64,
    id: &str,
    agent: Option<&str>,
    step: Option<u32>,
    event: HistoryEvent,
) -> HistoryRecord {
    HistoryRecord {
        ts_ms: ts,
        session_id: id.into(),
        project_id: "p".into(),
        agent_id: agent.map(String::from),
        kind: if step.is_some() {
            SessionKind::Task
        } else {
            SessionKind::Manual
        },
        plan_id: step.map(|_| "demo".into()),
        step,
        title: id.into(),
        event,
        exit_code: (event == HistoryEvent::Exited).then_some(if id == "fail" { 1 } else { 0 }),
        conversation_id: None,
        cwd: None,
        input_tokens: None,
        output_tokens: None,
        model: None,
        cost_usd: None,
        skills: Default::default(),
    }
}

fn sample() -> Vec<HistoryRecord> {
    use HistoryEvent::*;
    let s = Some("claude-sonnet");
    let o = Some("claude-opus");
    vec![
        // step 1: sonnet fails, opus redoes it and succeeds
        rec(1_000, "fail", s, Some(1), Started),
        rec(2_000, "fail", s, Some(1), Waiting),
        rec(3_000, "fail", s, Some(1), Resumed),
        rec(11_000, "fail", s, Some(1), Exited),
        rec(20_000, "redo", o, Some(1), Started),
        rec(21_000, "redo", o, Some(1), Waiting),
        rec(50_000, "redo", o, Some(1), Exited),
        // step 2: sonnet succeeds; a manual sonnet session still running; a shell
        rec(60_000, "ok", s, Some(2), Started),
        rec(90_000, "ok", s, Some(2), Exited),
        rec(95_000, "chat", s, None, Started),
        rec(96_000, "shell", None, None, Started),
    ]
}

#[test]
fn sessions_are_summarized_newest_first() {
    let all = summarize(&sample());
    let ids: Vec<&str> = all.iter().map(|s| s.session_id.as_str()).collect();
    assert_eq!(ids, ["shell", "chat", "ok", "redo", "fail"]);
    let fail = &all[4];
    assert_eq!((fail.started_ms, fail.ended_ms), (1_000, Some(11_000)));
    assert_eq!((fail.waits, fail.exit_code), (1, Some(1)));
    assert_eq!(all[1].ended_ms, None);
}

#[test]
fn agent_numbers_count_steps_reruns_waits_and_time() {
    let stats = agent_stats(&summarize(&sample()));
    assert_eq!(stats.len(), 2);
    let opus = &stats[0];
    assert_eq!(opus.agent_id, "claude-opus");
    assert_eq!((opus.sessions, opus.steps_done, opus.reruns), (1, 1, 1));
    assert_eq!((opus.waits, opus.avg_duration_s), (1, 30));
    let sonnet = &stats[1];
    assert_eq!(
        (sonnet.sessions, sonnet.steps_done, sonnet.reruns),
        (3, 1, 0)
    );
    // ended: 10 s and 30 s; the running chat is not counted
    assert_eq!((sonnet.waits, sonnet.avg_duration_s), (1, 20));
}

#[test]
fn no_records_give_no_numbers() {
    assert!(summarize(&[]).is_empty());
    assert!(agent_stats(&[]).is_empty());
}

#[test]
fn summaries_are_not_sessions() {
    let mut records = sample();
    let mut s = HistoryRecord::summary("p", "2o/x/step-1", "llama3.2:3b", 9_000);
    s.input_tokens = Some(400);
    assert!(s.is_summary() && !records[0].is_summary());
    let before = summarize(&records).len();
    records.push(s);
    assert_eq!(summarize(&records).len(), before);
}
