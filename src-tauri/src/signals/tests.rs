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

fn act(answer: Option<u64>, output: Option<u64>, now: u64) -> Activity {
    Activity {
        last_answer_ms: answer,
        last_interrupt_ms: None,
        last_output_ms: output,
        now_ms: now,
    }
}

fn stopped(interrupt: u64, now: u64) -> Activity {
    Activity {
        last_interrupt_ms: Some(interrupt),
        ..act(None, Some(interrupt), now)
    }
}

#[test]
fn signals_win_over_the_heuristic() {
    let running = Signal {
        state: SignalState::Running,
        ..W
    };
    let busy = act(Some(1), Some(10), 20);
    assert!(pick_waiting(None, true, busy));
    assert!(!pick_waiting(None, false, busy));
    assert!(!pick_waiting(Some(running), true, busy));
    assert!(pick_waiting(Some(W), false, act(None, Some(10), 20)));
    assert!(pick_waiting(Some(W), false, act(Some(4), Some(10), 20)));
    assert!(!pick_waiting(Some(W), true, act(Some(5), Some(10), 20)));
}

#[test]
fn an_answer_without_a_reaction_keeps_waiting() {
    // Enter on an empty prompt: nothing printed after it.
    assert!(!pick_waiting(
        Some(W),
        false,
        act(Some(100), Some(100), 5_000)
    ));
    assert!(pick_waiting(
        Some(W),
        false,
        act(Some(100), Some(100), 6_100)
    ));
    // The agent works: its spinner keeps printing.
    assert!(!pick_waiting(
        Some(W),
        false,
        act(Some(100), Some(60_000), 61_000)
    ));
}

const RUNNING: Signal = Signal {
    state: SignalState::Running,
    at_ms: 1_000,
};

#[test]
fn a_long_silent_command_keeps_running() {
    // cargo build prints nothing for ten minutes.
    let silent = act(None, Some(2_000), 600_000);
    assert!(!pick_waiting(Some(RUNNING), true, silent));
}

#[test]
fn esc_stops_the_agent_after_a_grace() {
    assert!(!pick_waiting(Some(RUNNING), false, stopped(5_000, 7_999)));
    assert!(pick_waiting(Some(RUNNING), false, stopped(5_000, 8_000)));
    // Esc before the last "running": the agent went on after it.
    assert!(!pick_waiting(Some(RUNNING), false, stopped(500, 60_000)));
}

#[test]
fn esc_and_more_work_keeps_running() {
    let next = Signal {
        at_ms: 6_000,
        ..RUNNING
    };
    assert!(!pick_waiting(Some(next), false, stopped(5_000, 60_000)));
}

#[test]
fn only_esc_alone_and_ctrl_c_are_interrupts() {
    assert!(is_interrupt("\x1b"));
    assert!(is_interrupt("\x03"));
    assert!(!is_interrupt("\x1b[A"));
    assert!(!is_interrupt("\x1bb"));
    assert!(!is_interrupt("\r"));
    assert!(!is_interrupt("c"));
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
