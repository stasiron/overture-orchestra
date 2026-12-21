use super::*;

fn entry(branch: &str, head: &str, ms: u64) -> SummaryEntry {
    SummaryEntry {
        repo: "C:/repo".into(),
        branch: branch.into(),
        head_sha: head.into(),
        text: format!("text {branch} {head}"),
        model: "m:1b".into(),
        created_ms: ms,
    }
}

#[test]
fn put_get_and_reload() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("sub").join(FILE);
    let c = SummaryCache::load(path.clone());
    assert!(c.is_empty());
    c.put(entry("2o/x/step-1", "aaa", 1)).unwrap();
    assert_eq!(
        c.get("C:/repo", "2o/x/step-1", "aaa").unwrap().text,
        "text 2o/x/step-1 aaa"
    );
    assert!(
        c.get("C:/repo", "2o/x/step-1", "bbb").is_none(),
        "new commit, no summary"
    );

    let again = SummaryCache::load(path);
    assert_eq!(again.len(), 1);
    assert!(again.get("C:/repo", "2o/x/step-1", "aaa").is_some());
}

#[test]
fn same_key_is_replaced() {
    let d = tempfile::tempdir().unwrap();
    let c = SummaryCache::load(d.path().join(FILE));
    c.put(entry("b", "h", 1)).unwrap();
    let mut newer = entry("b", "h", 2);
    newer.text = "again".into();
    c.put(newer).unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c.get("C:/repo", "b", "h").unwrap().text, "again");
}

#[test]
fn oldest_are_dropped_beyond_the_limit() {
    let d = tempfile::tempdir().unwrap();
    let c = SummaryCache::load(d.path().join(FILE));
    for n in 0..(MAX_ENTRIES as u64 + 3) {
        c.put(entry("b", &format!("h{n}"), n)).unwrap();
    }
    assert_eq!(c.len(), MAX_ENTRIES);
    assert!(c.get("C:/repo", "b", "h0").is_none());
    assert!(c.get("C:/repo", "b", "h2").is_none());
    assert!(c.get("C:/repo", "b", "h3").is_some());
}

#[test]
fn broken_file_starts_empty() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join(FILE);
    std::fs::write(&path, "not json").unwrap();
    assert!(SummaryCache::load(path).is_empty());
}
