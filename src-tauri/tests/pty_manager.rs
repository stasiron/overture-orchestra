#![cfg(windows)]

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use overture_orchestra_lib::command::CommandSpec;
use overture_orchestra_lib::config::Provider;
use overture_orchestra_lib::pty::manager::{PtyError, SessionManager};
use overture_orchestra_lib::pty::{OutputSink, SessionInfo, SessionKind, SessionStatus};

enum Event {
    Output(String, String),
    Status(SessionInfo),
}

struct ChannelSink(Mutex<Sender<Event>>);

impl OutputSink for ChannelSink {
    fn output(&self, id: &str, data: &str) {
        let _ = self
            .0
            .lock()
            .unwrap()
            .send(Event::Output(id.into(), data.into()));
    }
    fn status(&self, info: &SessionInfo) {
        let _ = self.0.lock().unwrap().send(Event::Status(info.clone()));
    }
}

fn manager() -> (SessionManager, Receiver<Event>) {
    let (tx, rx) = channel();
    (
        SessionManager::new(Arc::new(ChannelSink(Mutex::new(tx)))),
        rx,
    )
}

fn spec(args: &[&str]) -> CommandSpec {
    CommandSpec {
        program: PathBuf::from("cmd.exe"),
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd: std::env::temp_dir(),
    }
}

fn meta(kind: SessionKind, provider: Option<Provider>) -> SessionInfo {
    SessionInfo {
        id: String::new(),
        project_id: "p1".into(),
        agent_id: None,
        provider,
        kind,
        plan_slug: None,
        step: None,
        cwd: String::new(),
        branch: None,
        conversation_id: None,
        status: SessionStatus::Running,
        exit_code: None,
        started_at_ms: 0,
        title: "test".into(),
    }
}

/// Waits up to 10 s for the session to exit; returns all of its output.
fn wait_exit(rx: &Receiver<Event>, id: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut out = String::new();
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(Event::Output(sid, data)) if sid == id => out.push_str(&data),
            Ok(Event::Status(i)) if i.id == id && i.status == SessionStatus::Exited => return out,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    panic!("session {id} did not exit in 10 s; output so far: {out:?}");
}

#[test]
fn echo_output_arrives_and_session_exits() {
    let (m, rx) = manager();
    let info = m
        .start(
            spec(&["/d", "/c", "echo 2o-test"]),
            meta(SessionKind::Shell, None),
            80,
            24,
            None,
        )
        .unwrap();
    let out = wait_exit(&rx, &info.id);
    assert!(out.contains("2o-test"), "output: {out:?}");
    assert!(m.snapshot(&info.id).unwrap().contains("2o-test"));
    assert_eq!(m.list()[0].status, SessionStatus::Exited);
}

#[test]
fn task_limit_is_counted_per_provider() {
    let (m, _rx) = manager();
    let ping = || spec(&["/d", "/c", "ping -t 127.0.0.1"]);
    let claude = || meta(SessionKind::Task, Some(Provider::Claude));
    m.start(ping(), claude(), 80, 24, Some(1)).unwrap();
    let err = m.start(ping(), claude(), 80, 24, Some(1)).unwrap_err();
    assert!(matches!(err, PtyError::Limit { limit: 1, .. }), "{err}");
    m.start(
        ping(),
        meta(SessionKind::Task, Some(Provider::Antigravity)),
        80,
        24,
        Some(1),
    )
    .unwrap();
    m.start(ping(), claude(), 80, 24, None).unwrap();
    m.start(
        ping(),
        meta(SessionKind::Manual, Some(Provider::Claude)),
        80,
        24,
        Some(1),
    )
    .unwrap();
    assert_eq!(m.running_tasks(&Provider::Claude), 2);
    assert_eq!(m.list().len(), 4);
    m.kill_all();
    assert!(m.list().is_empty());
}

#[test]
fn kill_ends_a_long_running_program() {
    let (m, rx) = manager();
    let info = m
        .start(
            spec(&["/d", "/c", "ping -t 127.0.0.1"]),
            meta(SessionKind::Shell, None),
            80,
            24,
            None,
        )
        .unwrap();
    std::thread::sleep(Duration::from_millis(700));
    m.write(&info.id, "").unwrap();
    m.resize(&info.id, 120, 40).unwrap();
    m.kill(&info.id).unwrap();
    wait_exit(&rx, &info.id);
    assert!(matches!(m.kill(&info.id), Err(PtyError::NotFound(_))));
}
