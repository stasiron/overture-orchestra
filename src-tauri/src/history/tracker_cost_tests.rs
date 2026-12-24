use super::*;

#[test]
fn cost_follows_every_event_after_started_so_a_clear_is_seen() {
    let dir = tempfile::tempdir().unwrap();
    let cost = |usd| {
        let r = UsageReport {
            session_id: "s1".into(),
            cost_usd: Some(usd),
            ..Default::default()
        };
        crate::usage::store::write(dir.path(), &r).unwrap();
    };
    let t = HistoryTracker::default();
    let mut i = info(SessionStatus::Running);
    i.skills.modes.insert("ponytail".into(), "ultra".into());
    cost(1.0);
    let r = t.observe(&i, 150, Some(dir.path()));
    assert_eq!((r[0].cost_usd, &r[0].skills), (None, &i.skills));
    let d = Some(dir.path());
    let r = t.observe(&info(SessionStatus::Waiting), 300, d);
    assert_eq!(r[0].cost_usd, Some(1.0));
    cost(0.0); // `/clear`, then the next prompt
    let r = t.observe(&info(SessionStatus::Running), 400, d);
    assert_eq!(r[0].cost_usd, Some(0.0));
}
