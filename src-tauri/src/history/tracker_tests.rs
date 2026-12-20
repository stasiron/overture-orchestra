use super::*;
use crate::usage::UsageReport;

fn info(status: SessionStatus) -> SessionInfo {
    SessionInfo {
        id: "s1".into(),
        project_id: "p".into(),
        agent_id: Some("claude-opus".into()),
        provider: Some(Provider::Claude),
        plan_id: Some("demo".into()),
        step: Some(3),
        cwd: "C:/wt/step-3".into(),
        started_at_ms: 100,
        status,
        ..Default::default()
    }
}

fn events(t: &HistoryTracker, s: SessionStatus, now: u64) -> Vec<HistoryEvent> {
    t.observe(&info(s), now, None)
        .iter()
        .map(|r| r.event)
        .collect()
}

#[test]
fn a_session_lifetime_gives_one_event_per_change() {
    let t = HistoryTracker::default();
    let first = t.observe(&info(SessionStatus::Running), 150, None);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].event, HistoryEvent::Started);
    assert_eq!(first[0].ts_ms, 100);
    assert_eq!(first[0].step, Some(3));
    assert_eq!(first[0].cwd.as_deref(), Some("C:/wt/step-3"));
    assert!(events(&t, SessionStatus::Running, 200).is_empty());
    assert_eq!(
        events(&t, SessionStatus::Waiting, 300),
        [HistoryEvent::Waiting]
    );
    assert_eq!(
        events(&t, SessionStatus::Running, 400),
        [HistoryEvent::Resumed]
    );
    assert_eq!(
        events(&t, SessionStatus::Exited, 500),
        [HistoryEvent::Exited]
    );
    assert!(events(&t, SessionStatus::Exited, 600).is_empty());
    assert!(events(&t, SessionStatus::Running, 700).is_empty());
}

#[test]
fn exit_from_waiting_and_unseen_sessions_are_recorded() {
    let t = HistoryTracker::default();
    assert_eq!(
        events(&t, SessionStatus::Waiting, 200),
        [HistoryEvent::Started, HistoryEvent::Waiting]
    );
    assert_eq!(
        events(&t, SessionStatus::Exited, 300),
        [HistoryEvent::Exited]
    );
    let u = HistoryTracker::default();
    assert_eq!(
        events(&u, SessionStatus::Exited, 50),
        [HistoryEvent::Started, HistoryEvent::Exited]
    );
}

#[test]
fn the_conversation_id_comes_from_the_session() {
    let t = HistoryTracker::default();
    let mut i = info(SessionStatus::Running);
    i.conversation_id = Some("c-1".into());
    let r = t.observe(&i, 150, None);
    assert_eq!(r[0].conversation_id.as_deref(), Some("c-1"));
}

fn report(dir: &Path, id: Option<&str>, tokens: Option<(u64, u64)>, model: Option<&str>) {
    let report = UsageReport {
        session_id: "s1".into(),
        conversation_id: id.map(String::from),
        context_used_pct: None,
        context_size: None,
        five_hour: None,
        seven_day: None,
        input_tokens: tokens.map(|t| t.0),
        output_tokens: tokens.map(|t| t.1),
        model: model.map(String::from),
        at_ms: 200,
    };
    crate::usage::store::write(dir, &report).unwrap();
}

#[test]
fn a_continued_claude_conversation_gets_its_id_from_the_status_line_and_keeps_it() {
    let dir = tempfile::tempdir().unwrap();
    let t = HistoryTracker::default();
    let r = t.observe(&info(SessionStatus::Running), 150, Some(dir.path()));
    assert_eq!(r[0].conversation_id, None);
    report(dir.path(), Some("c-9"), None, None);
    let r = t.observe(&info(SessionStatus::Waiting), 300, Some(dir.path()));
    assert_eq!(r[0].conversation_id.as_deref(), Some("c-9"));
    // The report may be gone by the time the session exits; the id is remembered.
    std::fs::remove_dir_all(dir.path()).unwrap();
    let r = t.observe(&info(SessionStatus::Exited), 400, Some(dir.path()));
    assert_eq!(r[0].conversation_id.as_deref(), Some("c-9"));
}

#[test]
fn other_providers_never_read_the_status_line() {
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), Some("c-1"), None, None);
    let claude = status_line_id(&info(SessionStatus::Running), Some(dir.path()));
    assert_eq!(claude.as_deref(), Some("c-1"));
    let mut i = info(SessionStatus::Running);
    i.provider = Some(Provider::Antigravity);
    assert_eq!(status_line_id(&i, Some(dir.path())), None);
    assert_eq!(status_line_id(&info(SessionStatus::Running), None), None);
}

#[test]
fn turn_ends_carry_the_status_line_tokens_and_model() {
    let dir = tempfile::tempdir().unwrap();
    report(dir.path(), None, Some((900, 40)), Some("opus"));
    let d = Some(dir.path());
    let got = |r: &HistoryRecord| (r.event, r.input_tokens, r.output_tokens, r.model.clone());
    let t = HistoryTracker::default();
    let r = t.observe(&info(SessionStatus::Waiting), 300, d);
    assert_eq!(got(&r[0]), (HistoryEvent::Started, None, None, None));
    let opus = Some("opus".to_string());
    assert_eq!(
        got(&r[1]),
        (HistoryEvent::Waiting, Some(900), Some(40), opus.clone())
    );
    let r = t.observe(&info(SessionStatus::Running), 400, d);
    assert_eq!(got(&r[0]), (HistoryEvent::Resumed, None, None, None));
    // agy writes the same report; a session without an agent (a shell) has none.
    let mut agy = info(SessionStatus::Exited);
    agy.provider = Some(Provider::Antigravity);
    let r = t.observe(&agy, 500, d);
    assert_eq!(
        got(&r[0]),
        (HistoryEvent::Exited, Some(900), Some(40), opus)
    );
    agy.provider = None;
    let r = HistoryTracker::default().observe(&agy, 600, d);
    assert_eq!(got(&r[1]), (HistoryEvent::Exited, None, None, None));
}
