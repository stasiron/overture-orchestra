use super::*;
use crate::history::HistoryEvent;
use crate::pty::SessionKind;

// 2026-12-17T10:00:00Z and 2026-01-31T23:59:59Z
const DEC: u64 = 1_797_501_600_000;
const JAN_END: u64 = 1_769_903_999_000;

fn rec(ts_ms: u64, id: &str, event: HistoryEvent) -> HistoryRecord {
    HistoryRecord {
        ts_ms,
        session_id: id.into(),
        project_id: "p".into(),
        agent_id: Some("claude-sonnet".into()),
        kind: SessionKind::Task,
        plan_id: Some("demo".into()),
        step: Some(2),
        title: "t".into(),
        event,
        exit_code: None,
        conversation_id: None,
        cwd: None,
        input_tokens: None,
        output_tokens: None,
        model: None,
        cost_usd: None,
        skills: Default::default(),
    }
}

#[test]
fn year_month_of_known_dates() {
    assert_eq!(year_month(0), (1970, 1));
    assert_eq!(year_month(DEC), (2026, 12));
    assert_eq!(year_month(JAN_END), (2026, 1));
    assert_eq!(year_month(JAN_END + 1000), (2026, 2));
    // 2024-02-29T12:00:00Z (leap day)
    assert_eq!(year_month(1_709_208_000_000), (2024, 2));
}

#[test]
fn names_round_trip_and_reject_others() {
    assert_eq!(file_name((2026, 3)), "sessions-2026-03.jsonl");
    assert_eq!(
        parse_name("sessions-2026-03.jsonl"),
        Some(month_index((2026, 3)))
    );
    assert_eq!(parse_name("sessions-2026-13.jsonl"), None);
    assert_eq!(parse_name("notes.txt"), None);
}

#[test]
fn appends_reads_back_across_months_and_skips_broken_lines() {
    let dir = tempfile::tempdir().unwrap();
    let log = HistoryLog::new(dir.path().join("history"));
    log.append(&rec(JAN_END, "a", HistoryEvent::Started))
        .unwrap();
    log.append(&rec(DEC, "b", HistoryEvent::Started)).unwrap();
    log.append(&rec(DEC + 5, "b", HistoryEvent::Exited))
        .unwrap();
    let dec_file = dir.path().join("history").join("sessions-2026-12.jsonl");
    let mut text = std::fs::read_to_string(&dec_file).unwrap();
    text.push_str("{broken\n");
    std::fs::write(&dec_file, text).unwrap();

    let all = log.read_since(0);
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].session_id, "a");
    assert_eq!(all[2].event, HistoryEvent::Exited);
    let recent = log.read_since(DEC);
    assert_eq!(recent.len(), 2);
    assert!(recent.iter().all(|r| r.session_id == "b"));
}

#[test]
fn reading_a_missing_folder_gives_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(HistoryLog::new(dir.path().join("none"))
        .read_since(0)
        .is_empty());
}

#[test]
fn prune_keeps_six_months_before_the_current_one() {
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "sessions-2026-05.jsonl",
        "sessions-2026-06.jsonl",
        "sessions-2026-12.jsonl",
        "other.txt",
    ] {
        std::fs::write(dir.path().join(name), "").unwrap();
    }
    HistoryLog::new(dir.path().to_path_buf()).prune(DEC);
    let exists = |n: &str| dir.path().join(n).exists();
    assert!(!exists("sessions-2026-05.jsonl"));
    assert!(exists("sessions-2026-06.jsonl"));
    assert!(exists("sessions-2026-12.jsonl"));
    assert!(exists("other.txt"));
}

#[test]
fn records_of_older_versions_have_no_conversation_or_folder() {
    let old = r#"{"tsMs":1,"sessionId":"s","projectId":"p","agentId":null,"kind":"task","planId":"demo","step":2,"title":"t","event":"started","exitCode":null}"#;
    let r: HistoryRecord = serde_json::from_str(old).unwrap();
    assert_eq!((r.conversation_id, r.cwd), (None, None));
}
