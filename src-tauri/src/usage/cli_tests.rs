use super::*;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn normal_start_is_not_handled() {
    let mut out = Vec::new();
    assert!(!run(
        &args(&["2o.exe"]),
        None,
        &mut "".as_bytes(),
        &mut out,
        1
    ));
    assert!(out.is_empty());
}

#[test]
fn statusline_writes_report_and_prints_line() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().to_string_lossy().to_string();
    let json = r#"{"session_id":"c","context_window":{"used_percentage":25}}"#;
    let mut out = Vec::new();
    let a = args(&["2o.exe", FLAG, &d]);
    assert!(run(
        &a,
        Some("s-1".into()),
        &mut json.as_bytes(),
        &mut out,
        9
    ));
    assert_eq!(
        String::from_utf8(out).unwrap().trim(),
        "2O · context 75% left"
    );
    assert_eq!(store::read(dir.path(), "s-1").unwrap().at_ms, 9);
}

#[test]
fn without_a_2o_session_it_only_prints() {
    let mut out = Vec::new();
    let a = args(&["2o.exe", FLAG]);
    assert!(run(&a, None, &mut "{}".as_bytes(), &mut out, 1));
    assert_eq!(String::from_utf8(out).unwrap().trim(), "2O");
}

#[test]
fn settings_point_at_this_exe() {
    let s = settings_json(
        Path::new(r"C:\A B\2o.exe"),
        Path::new(r"C:\data\status"),
        Path::new(r"C:\data\signals"),
    );
    let v: serde_json::Value = serde_json::from_str(&s).unwrap();
    assert_eq!(
        v["statusLine"]["command"],
        r#""C:/A B/2o.exe" --statusline "C:/data/status""#
    );
    assert!(v["hooks"]["Stop"].is_array());
    let dir = tempfile::tempdir().unwrap();
    let paths = prepare(dir.path(), Path::new("x.exe"), 1).unwrap();
    assert!(paths.settings.unwrap().is_file() && paths.dir.is_dir());
    assert!(paths.agy_settings.unwrap().is_file());
    assert!(dir.path().join(crate::signals::DIR).is_dir());
}

#[test]
fn agy_settings_have_an_unquoted_status_line() {
    let s = agy_settings_json(Path::new(r"C:\2o\2o.exe"), Path::new(r"C:\data\status"));
    let v: serde_json::Value = serde_json::from_str(&s).unwrap();
    assert_eq!(
        v["statusLine"]["command"],
        "C:/2o/2o.exe --statusline C:/data/status"
    );
    let spaced = agy_settings_json(Path::new(r"C:\A B\2o.exe"), Path::new(r"C:\d"));
    assert!(spaced.contains(r#"\"C:/A B/2o.exe\""#));
}

#[test]
fn agy_status_line_writes_its_state_as_a_signal() {
    let data = tempfile::tempdir().unwrap();
    let status = data.path().join(STATUS_DIR);
    let d = status.to_string_lossy().to_string();
    let a = args(&["2o.exe", FLAG, &d]);
    let mut out = Vec::new();
    let idle = r#"{"agent_state":"idle","context_window":{"total_input_tokens":17402,"total_output_tokens":37}}"#;
    assert!(run(
        &a,
        Some("g-1".into()),
        &mut idle.as_bytes(),
        &mut out,
        5
    ));
    let signals = data.path().join(crate::signals::DIR);
    let s = crate::signals::read_signal(&signals, "g-1").unwrap();
    assert_eq!(
        (s.state, s.at_ms),
        (crate::signals::SignalState::Waiting, 5)
    );
    let r = store::read(&status, "g-1").unwrap();
    assert_eq!((r.input_tokens, r.output_tokens), (Some(17402), Some(37)));
    let busy = r#"{"agent_state":"working"}"#;
    assert!(run(
        &a,
        Some("g-1".into()),
        &mut busy.as_bytes(),
        &mut out,
        6
    ));
    let s = crate::signals::read_signal(&signals, "g-1").unwrap();
    assert_eq!(s.state, crate::signals::SignalState::Running);
    // Claude sends no agent state: no signal is written.
    assert!(run(
        &a,
        Some("c-1".into()),
        &mut "{}".as_bytes(),
        &mut out,
        7
    ));
    assert!(crate::signals::read_signal(&signals, "c-1").is_none());
}
