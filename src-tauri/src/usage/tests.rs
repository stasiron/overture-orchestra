use super::*;

const FULL: &str = r#"{
  "session_id": "c-1",
  "transcript_path": "ignored",
  "context_window": {"used_percentage": 42.5, "remaining_percentage": 57.5, "context_window_size": 200000},
  "rate_limits": {
    "five_hour": {"used_percentage": 23, "resets_at": 1797440000},
    "seven_day": {"used_percentage": 61.2, "resets_at": null}
  }
}"#;

#[test]
fn reads_context_and_limits() {
    let r = parse(FULL, "s-1", 5).unwrap();
    assert_eq!(r.session_id, "s-1");
    assert_eq!(r.conversation_id.as_deref(), Some("c-1"));
    assert_eq!(r.context_used_pct, Some(42.5));
    assert_eq!(r.context_size, Some(200_000));
    let five = r.five_hour.clone().unwrap();
    assert_eq!(five.used_pct, 23.0);
    assert_eq!(five.resets_at_ms, Some(1_797_440_000_000));
    assert_eq!(r.seven_day.clone().unwrap().resets_at_ms, None);
    assert_eq!(
        line(Some(&r)),
        "2O · context 58% left · 5h limit 77% left · week 39% left"
    );
}

#[test]
fn missing_parts_are_unknown() {
    let r = parse(r#"{"session_id":"c"}"#, "s", 1).unwrap();
    assert!(r.context_used_pct.is_none() && r.five_hour.is_none());
    assert_eq!(line(Some(&r)), "2O");
    assert!(parse("not json", "s", 1).is_none());
    assert_eq!(line(None), "2O");
}
