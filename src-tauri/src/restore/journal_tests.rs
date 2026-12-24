use super::*;
use crate::pty::{SessionKind, SessionStatus};
use crate::usage::UsageReport;

fn info(id: &str, status: SessionStatus) -> SessionInfo {
    SessionInfo {
        id: id.into(),
        project_id: "p1".into(),
        agent_id: Some("claude-sonnet".into()),
        provider: Some(Provider::Claude),
        kind: SessionKind::Task,
        plan_id: Some("stage-5".into()),
        step: Some(3),
        cwd: "C:/wt/step-3".into(),
        branch: Some("2o/stage-5/step-3".into()),
        conversation_id: Some("c-1".into()),
        status,
        title: "Step 3".into(),
        ..Default::default()
    }
}

fn journal(dir: &tempfile::TempDir) -> (Journal, std::path::PathBuf) {
    let path = dir.path().join("data").join(FILE);
    (Journal::open(path.clone()), path)
}

fn on_disk(path: &Path) -> Vec<OpenSession> {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn start_and_change_upsert_one_entry_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let (j, path) = journal(&dir);
    j.observe(&info("s1", SessionStatus::Running), 10).unwrap();
    let mut waiting = info("s1", SessionStatus::Waiting);
    waiting.has_history = true;
    j.observe(&waiting, 20).unwrap();
    let saved = on_disk(&path);
    assert_eq!(saved.len(), 1);
    let s = &saved[0];
    assert_eq!(
        (s.session_id.as_str(), s.step, s.has_history),
        ("s1", Some(3), true)
    );
    assert_eq!(s.kind, SessionKind::Task);
    assert_eq!(s.branch.as_deref(), Some("2o/stage-5/step-3"));
    assert_eq!(s.closed_at_ms, 20);
    assert!(!path.with_extension("json.tmp").exists());
    let json = std::fs::read_to_string(&path).unwrap();
    assert!(json.contains("\"conversationId\": \"c-1\""));
}

#[test]
fn closing_by_the_human_removes_the_entry() {
    let dir = tempfile::tempdir().unwrap();
    let (j, path) = journal(&dir);
    j.observe(&info("s1", SessionStatus::Running), 1).unwrap();
    j.observe(&info("s2", SessionStatus::Running), 2).unwrap();
    j.observe(&info("s1", SessionStatus::Exited), 3).unwrap();
    let ids: Vec<_> = on_disk(&path).into_iter().map(|s| s.session_id).collect();
    assert_eq!(ids, ["s2"]);
    // An unknown session's exit changes nothing.
    j.observe(&info("s9", SessionStatus::Exited), 4).unwrap();
    assert_eq!(j.list().len(), 1);
}

#[test]
fn quit_freezes_the_entries() {
    let dir = tempfile::tempdir().unwrap();
    let (j, path) = journal(&dir);
    j.observe(&info("s1", SessionStatus::Running), 1).unwrap();
    j.observe(&info("s2", SessionStatus::Waiting), 2).unwrap();
    j.freeze().unwrap();
    // kill_all: the exits arrive after the freeze and must not clear anything.
    j.observe(&info("s1", SessionStatus::Exited), 3).unwrap();
    j.observe(&info("s2", SessionStatus::Exited), 4).unwrap();
    j.observe(&info("s3", SessionStatus::Running), 5).unwrap();
    let saved = on_disk(&path);
    assert_eq!(saved.len(), 2);
    assert!(saved.iter().all(|s| s.closed_at_ms > 5));
    j.freeze().unwrap();
}

#[test]
fn take_returns_the_last_run_and_clears_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let (old, path) = journal(&dir);
    old.observe(&info("s1", SessionStatus::Running), 1).unwrap();
    drop(old);
    let (j, _) = journal(&dir);
    let last = j.take();
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].session_id, "s1");
    assert!(on_disk(&path).is_empty());
    assert!(j.take().is_empty());
}

#[test]
fn a_missing_or_corrupt_file_gives_nothing_to_restore() {
    let dir = tempfile::tempdir().unwrap();
    let (j, path) = journal(&dir);
    assert!(j.take().is_empty());
    std::fs::write(&path, "{ not json").unwrap();
    assert!(j.take().is_empty());
}

#[test]
fn the_status_line_id_is_kept_once_known() {
    let dir = tempfile::tempdir().unwrap();
    let usage = dir.path().join("status");
    let mut live = info("s1", SessionStatus::Running);
    live.conversation_id = None;
    assert!(with_status_line_id(&live, &usage).is_none());
    let report = UsageReport {
        session_id: "s1".into(),
        conversation_id: Some("c-7".into()),
        at_ms: 1,
        ..Default::default()
    };
    crate::usage::store::write(&usage, &report).unwrap();
    let known = with_status_line_id(&live, &usage).unwrap();
    assert_eq!(known.conversation_id.as_deref(), Some("c-7"));
    let (j, _) = journal(&dir);
    j.observe(&known, 1).unwrap();
    j.observe(&live, 2).unwrap();
    assert_eq!(j.list()[0].conversation_id.as_deref(), Some("c-7"));
    // Antigravity reopens its latest conversation in the folder: no id is looked up.
    live.provider = Some(Provider::Antigravity);
    assert!(with_status_line_id(&live, &usage).is_none());
}

#[test]
fn pending_lists_until_cleared() {
    let mut i = info("s1", SessionStatus::Running);
    i.skills = serde_json::from_str(r#"{"states":{"ua@x":"on"},"modes":{}}"#).unwrap();
    let saved = OpenSession::from_info(&i, 1);
    assert_eq!(saved.skills, i.skills);
    let p = Pending::new(vec![saved]);
    assert_eq!(p.list().len(), 1);
    assert_eq!(p.clear().len(), 1);
    assert!(p.list().is_empty());

    // Old journal entries without a `skills` field load with an empty SkillChoice.
    let old = r#"{"sessionId":"s1","projectId":"p1","agentId":"claude-sonnet","provider":"claude","kind":"manual","planId":null,"step":null,"cwd":"C:/p","branch":null,"title":"T","conversationId":"c1","hasHistory":true,"effort":null,"closedAtMs":1}"#;
    let parsed: OpenSession = serde_json::from_str(old).unwrap();
    assert!(parsed.skills.is_empty());
}
