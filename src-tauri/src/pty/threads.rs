use std::io::Read;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use portable_pty::Child;

use super::entry::{lock, Entry};
use super::utf8::Utf8Chunker;
use super::{now_ms, OutputSink, SessionStatus};
use crate::signals::{pick_waiting, read_signal, Activity};

const READ_BUFFER: usize = 8 * 1024;
const CONTROL_TICK: Duration = Duration::from_millis(500);
/// Lets the pseudo console hand over its last output before it is closed.
const EXIT_FLUSH: Duration = Duration::from_millis(200);
/// Device Status Report "where is the cursor?" and the answer "row 1, column 1".
const CURSOR_QUERY: &str = "\x1b[6n";
const CURSOR_AT_ORIGIN: &str = "\x1b[1;1R";

pub(super) fn spawn_reader(
    entry: Arc<Entry>,
    mut reader: Box<dyn Read + Send>,
    sink: Arc<dyn OutputSink>,
) {
    thread::spawn(move || {
        let id = entry.info().id;
        let mut chunker = Utf8Chunker::new();
        let mut buf = [0u8; READ_BUFFER];
        let mut answered_cursor_query = false;
        while let Ok(n @ 1..) = reader.read(&mut buf) {
            let mut text = chunker.push(&buf[..n]);
            if !answered_cursor_query && text.contains(CURSOR_QUERY) {
                // ConPTY asks once at start and waits; answer even with no UI attached,
                // and keep the query out of the scrollback so a replay cannot re-answer it.
                answered_cursor_query = true;
                text = text.replacen(CURSOR_QUERY, "", 1);
                let _ = entry.write(CURSOR_AT_ORIGIN);
            }
            if text.is_empty() {
                continue;
            }
            lock(&entry.ring).push(&text);
            lock(&entry.attention).on_output(&text, now_ms());
            sink.output(&id, &text);
        }
    });
}

pub(super) fn spawn_control(
    entry: Arc<Entry>,
    mut child: Box<dyn Child + Send + Sync>,
    sink: Arc<dyn OutputSink>,
) {
    thread::spawn(move || loop {
        thread::sleep(CONTROL_TICK);
        let exit = match child.try_wait() {
            Ok(None) => None,
            Ok(Some(status)) => Some(Some(status.exit_code() as i32)),
            Err(_) => Some(None),
        };
        if let Some(code) = exit {
            thread::sleep(EXIT_FLUSH);
            lock(&entry.master).take(); // closes the pseudo console; the reader ends
            let info = {
                let mut i = lock(&entry.info);
                i.status = SessionStatus::Exited;
                i.exit_code = code;
                i.clone()
            };
            sink.status(&info);
            return;
        }
        let now = now_ms();
        let (heuristic, last_output_ms) = {
            let a = lock(&entry.attention);
            (a.is_waiting(now), a.last_output_ms())
        };
        let signal = entry
            .signals
            .as_deref()
            .and_then(|dir| read_signal(dir, &lock(&entry.info).id));
        let activity = Activity {
            last_answer_ms: entry.last_answer_ms(),
            last_interrupt_ms: entry.last_interrupt_ms(),
            last_output_ms,
            now_ms: now,
        };
        let next = if pick_waiting(signal, heuristic, activity) {
            SessionStatus::Waiting
        } else {
            SessionStatus::Running
        };
        let changed = {
            let mut i = lock(&entry.info);
            (i.status != next).then(|| {
                i.status = next;
                i.clone()
            })
        };
        if let Some(info) = changed {
            sink.status(&info);
        }
    });
}
