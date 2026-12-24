use super::progress::LOG_LIMIT;
use super::{read, record, reset, set_known, LogEntry, Progress, PROGRESS_FILE};

fn entry(at_ms: u64) -> LogEntry {
    LogEntry {
        at_ms,
        concept_id: "commit".into(),
        event: "git.commit".into(),
        project_id: None,
        text: "t".into(),
    }
}

#[test]
fn record_known_and_reset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("learning").join(PROGRESS_FILE);
    assert_eq!(read(&path).unwrap(), Progress::default());
    record(&path, entry(1)).unwrap();
    record(&path, entry(2)).unwrap();
    set_known(&path, "commit", true).unwrap();
    let c = read(&path).unwrap().concepts["commit"].clone();
    assert_eq!((c.seen, c.last_seen_ms, c.known), (2, 2, true));
    let json = std::fs::read_to_string(&path).unwrap();
    assert!(json.contains("\"lastSeenMs\"") && json.contains("\"conceptId\""));
    assert_eq!(reset(&path).unwrap(), Progress::default());
    assert_eq!(read(&path).unwrap(), Progress::default());
}

#[test]
fn log_keeps_the_newest_entries() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(PROGRESS_FILE);
    let full = Progress {
        log: (0..LOG_LIMIT as u64).map(entry).collect(),
        ..Progress::default()
    };
    std::fs::write(&path, serde_json::to_string(&full).unwrap()).unwrap();
    let after = record(&path, entry(999)).unwrap();
    assert_eq!(after.log.len(), LOG_LIMIT);
    assert_eq!(after.log[0].at_ms, 1);
    assert_eq!(after.log[LOG_LIMIT - 1].at_ms, 999);
}

#[test]
fn damaged_file_is_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(PROGRESS_FILE);
    std::fs::write(&path, "{ nope").unwrap();
    assert_eq!(read(&path).unwrap(), Progress::default());
    let bad = dir.path().join("progress.bad.json");
    assert_eq!(std::fs::read_to_string(bad).unwrap(), "{ nope");
    assert_eq!(record(&path, entry(1)).unwrap().log.len(), 1);
}
