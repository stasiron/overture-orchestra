#![cfg(windows)]
//! A "running" agent stays running through silence and counts as stopped after Ctrl+C.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use overture_orchestra_lib::command::CommandSpec;
use overture_orchestra_lib::pty::{
    now_ms, OutputSink, SessionInfo, SessionKind, SessionManager, SessionStatus,
};
use overture_orchestra_lib::signals::{write_signal, Signal, SignalState};

struct Quiet;

impl OutputSink for Quiet {
    fn output(&self, _: &str, _: &str) {}
    fn status(&self, _: &SessionInfo) {}
}

fn status(m: &SessionManager) -> SessionStatus {
    m.list()[0].status.clone()
}

#[test]
fn ctrl_c_turns_a_running_agent_into_waiting() {
    let dir = tempfile::tempdir().unwrap();
    let m = SessionManager::new(Arc::new(Quiet)).with_signals(dir.path().to_path_buf());
    let spec = CommandSpec {
        program: PathBuf::from("cmd.exe"),
        args: vec!["/d".into(), "/k".into()],
        cwd: std::env::temp_dir(),
    };
    let meta = SessionInfo {
        kind: SessionKind::Shell,
        title: "test".into(),
        ..Default::default()
    };
    let info = m.start(spec, meta, 80, 24, None).unwrap();
    let running = Signal {
        state: SignalState::Running,
        at_ms: now_ms(),
    };
    write_signal(dir.path(), &info.id, running).unwrap();
    // The prompt prints nothing more: silence alone must not end "running".
    sleep(Duration::from_millis(1_500));
    assert_eq!(status(&m), SessionStatus::Running);
    m.write(&info.id, "\x03").unwrap();
    sleep(Duration::from_millis(1_000));
    assert_eq!(status(&m), SessionStatus::Running, "still in the grace");
    // Polled: the control thread may run late on a busy machine.
    let waiting = (0..40).any(|_| {
        sleep(Duration::from_millis(250));
        status(&m) == SessionStatus::Waiting
    });
    assert!(waiting, "Ctrl+C did not stop the agent in 11 s");
    m.kill_all();
}
