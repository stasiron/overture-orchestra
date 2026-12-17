use super::*;

const W: Signal = Signal {
    state: SignalState::Waiting,
    at_ms: 5,
};

#[test]
fn writes_reads_and_rejects_bad_ids() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(read_signal(dir.path(), "s-1"), None);
    write_signal(dir.path(), "s-1", W).unwrap();
    assert_eq!(read_signal(dir.path(), "s-1"), Some(W));
    assert!(write_signal(dir.path(), "../x", W).is_err());
    assert_eq!(read_signal(dir.path(), ""), None);
}

#[test]
fn signals_win_over_the_heuristic() {
    let running = Signal {
        state: SignalState::Running,
        ..W
    };
    assert!(pick_waiting(None, true, Some(1)));
    assert!(!pick_waiting(None, false, Some(1)));
    assert!(!pick_waiting(Some(running), true, Some(1)));
    assert!(pick_waiting(Some(W), false, None));
    assert!(pick_waiting(Some(W), false, Some(4)));
    assert!(!pick_waiting(Some(W), true, Some(5)));
}

#[test]
fn only_key_presses_and_enter_are_answers() {
    assert!(is_answer("\r"));
    assert!(is_answer("1"));
    assert!(is_answer("y"));
    assert!(is_answer("long reply\r"));
    assert!(!is_answer("\x1b[I"));
    assert!(!is_answer("\x1b[1;1R"));
    assert!(!is_answer("Roll back the production environment"));
    assert!(!is_answer(""));
}

#[test]
fn prune_removes_only_old_signals() {
    let dir = tempfile::tempdir().unwrap();
    write_signal(dir.path(), "old", W).unwrap();
    let fresh = Signal {
        at_ms: KEEP_MS,
        ..W
    };
    write_signal(dir.path(), "new", fresh).unwrap();
    prune(dir.path(), KEEP_MS + 10);
    assert_eq!(read_signal(dir.path(), "old"), None);
    assert_eq!(read_signal(dir.path(), "new"), Some(fresh));
}

#[test]
fn agy_status_states() {
    let v = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
    assert_eq!(
        from_status(&v(r#"{"agent_state":"idle"}"#)),
        Some(SignalState::Waiting)
    );
    assert_eq!(
        from_status(&v(r#"{"agent_state":"working"}"#)),
        Some(SignalState::Running)
    );
    let pending = r#"{"agent_state":"working","tool_confirmation_pending":true}"#;
    assert_eq!(from_status(&v(pending)), Some(SignalState::Waiting));
    assert_eq!(from_status(&v("{}")), None);
}
