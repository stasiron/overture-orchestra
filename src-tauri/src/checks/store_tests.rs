use super::*;

fn m(done: bool, note: &str) -> CheckMark {
    CheckMark {
        done,
        note: note.into(),
        text: "Click Run".into(),
        at_ms: 5,
    }
}

#[test]
fn missing_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_all(&dir.path().join(FILE)).is_empty());
}

#[test]
fn write_then_read() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("sub").join(FILE);
    mark(&p, "plan|1", m(true, "")).unwrap();
    mark(&p, "plan|2", m(false, "broken")).unwrap();
    let all = read_all(&p);
    assert_eq!(all.len(), 2);
    assert_eq!(all["plan|2"].note, "broken");
    assert!(!p.with_extension("json.tmp").exists());
}

#[test]
fn overwrite_replaces_mark() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(FILE);
    mark(&p, "plan|1", m(false, "bad")).unwrap();
    mark(&p, "plan|1", m(true, "")).unwrap();
    let all = read_all(&p);
    assert_eq!(all.len(), 1);
    assert_eq!(all["plan|1"], m(true, ""));
}

#[test]
fn corrupted_file_reads_empty_and_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(FILE);
    std::fs::write(&p, "{ not json").unwrap();
    assert!(read_all(&p).is_empty());
    mark(&p, "plan|1", m(true, "")).unwrap();
    assert_eq!(read_all(&p).len(), 1);
}

#[test]
fn serializes_camel_case() {
    let s = serde_json::to_string(&m(true, "")).unwrap();
    assert!(s.contains("\"atMs\":5"));
}
