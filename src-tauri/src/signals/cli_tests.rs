use super::*;
use crate::signals::read_signal;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn other_starts_are_not_handled() {
    assert!(!run(&args(&["2o.exe"]), None, &mut "".as_bytes(), 1));
    assert!(!run(
        &args(&["2o.exe", "--statusline"]),
        None,
        &mut "".as_bytes(),
        1
    ));
}

#[test]
fn hook_writes_the_state_of_the_2o_session() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let stop = r#"{"hook_event_name":"Stop"}"#;
    assert!(run(
        &args(&["2o.exe", FLAG, &d, "waiting"]),
        Some("s-1".into()),
        &mut stop.as_bytes(),
        7
    ));
    let s = read_signal(dir.path(), "s-1").unwrap();
    assert_eq!((s.state, s.at_ms), (SignalState::Waiting, 7));
    assert!(run(
        &args(&["2o.exe", FLAG, &d, "running"]),
        Some("s-1".into()),
        &mut "{}".as_bytes(),
        9
    ));
    assert_eq!(
        read_signal(dir.path(), "s-1").unwrap().state,
        SignalState::Running
    );
}

#[test]
fn sign_in_notices_unknown_states_and_missing_sessions_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let auth = r#"{"hook_event_name":"Notification","notification_type":"auth_success"}"#;
    assert!(run(
        &args(&["2o.exe", FLAG, &d, "waiting"]),
        Some("s".into()),
        &mut auth.as_bytes(),
        1
    ));
    assert!(run(
        &args(&["2o.exe", FLAG, &d, "later"]),
        Some("s".into()),
        &mut "".as_bytes(),
        1
    ));
    assert!(run(
        &args(&["2o.exe", FLAG, &d, "waiting"]),
        None,
        &mut "".as_bytes(),
        1
    ));
    assert_eq!(read_signal(dir.path(), "s"), None);
}

#[test]
fn hooks_call_this_exe_for_each_event() {
    let h = hooks_json(Path::new(r"C:\A B\2o.exe"), Path::new(r"C:\data\signals"));
    assert_eq!(
        h["Stop"][0]["hooks"][0]["command"],
        r#""C:/A B/2o.exe" --signal "C:/data/signals" waiting"#
    );
    assert_eq!(h["Stop"][0]["hooks"][0]["type"], "command");
    assert!(h["UserPromptSubmit"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap()
        .ends_with(" running"));
    assert_eq!(h["PostToolUse"][0]["matcher"], "*");
    assert!(h["Notification"][0].get("matcher").is_none());
    assert_eq!(h["SessionStart"][0]["matcher"], "startup|resume|clear");
    assert!(h["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap()
        .ends_with(" waiting"));
}
