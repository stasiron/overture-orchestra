use std::sync::Arc;

use super::start_tests::{cfg, step, usage};
use super::*;
use crate::config::Provider;
use crate::pty::{OutputSink, SessionKind};

struct NoSink;
impl OutputSink for NoSink {
    fn output(&self, _: &str, _: &str) {}
    fn status(&self, _: &SessionInfo) {}
}

#[test]
fn a_missing_folder_is_skipped_with_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    let s = step(&dir.path().join("removed-worktree"));
    let e = plan_restore(&cfg(), &usage(), &s).unwrap_err();
    assert!(e.starts_with("Folder no longer exists: "), "{e}");
}

#[test]
fn a_turned_off_provider_or_removed_agent_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg();
    c.disabled_providers = vec![Provider::Claude];
    let e = plan_restore(&c, &usage(), &step(dir.path())).unwrap_err();
    assert_eq!(e, "Agent claude-opus is turned off in Settings");
    let mut c = cfg();
    c.agents.retain(|a| a.id != "claude-opus");
    let e = plan_restore(&c, &usage(), &step(dir.path())).unwrap_err();
    assert_eq!(e, "Agent claude-opus was removed from Settings");
    let mut c = cfg();
    c.projects.clear();
    let e = plan_restore(&c, &usage(), &step(dir.path())).unwrap_err();
    assert_eq!(e, "The project was removed from 2O");
}

#[test]
fn restore_all_reports_each_session_and_skips_without_stopping() {
    let dir = tempfile::tempdir().unwrap();
    let m = SessionManager::new(Arc::new(NoSink));
    let mut gone = step(&dir.path().join("gone"));
    gone.title = "Step 4".into();
    let items = [gone, step(dir.path())];
    let results = restore_all(&cfg(), &m, &usage(), &items);
    let live = m.list();
    m.kill_all();
    assert_eq!(live.len(), 1);
    assert_eq!(
        (live[0].kind.clone(), live[0].step),
        (SessionKind::Task, Some(3))
    );
    assert_eq!(results.len(), 2);
    assert!(!results[0].ok && results[0].message.starts_with("Folder no longer exists"));
    assert_eq!(results[1].title, "Step 3");
    assert!(results[1].ok, "{}", results[1].message);
    assert_eq!(results[1].message, "");
}

#[test]
fn a_switched_off_model_or_level_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg();
    let opus = c.agents.iter().position(|a| a.id == "claude-opus").unwrap();
    // The session ran at level max.
    c.agents[opus].disabled_efforts = vec!["max".into()];
    let e = plan_restore(&c, &usage(), &step(dir.path())).unwrap_err();
    assert_eq!(
        e,
        "Level \"max\" of Claude Opus is turned off in Settings → Agents"
    );
    c.agents[opus].enabled = false;
    let e = plan_restore(&c, &usage(), &step(dir.path())).unwrap_err();
    assert_eq!(
        e,
        "Agent \"Claude Opus\" is turned off in Settings → Agents"
    );
}
