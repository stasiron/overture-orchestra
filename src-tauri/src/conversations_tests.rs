use super::*;

fn conv(id: &str, project: &str, t: u64) -> RecentConversation {
    RecentConversation {
        id: id.into(),
        project_id: project.into(),
        agent_id: "claude-sonnet".into(),
        title: format!("task {id}"),
        started_at_ms: t,
    }
}

#[test]
fn titles_come_from_the_prompt() {
    assert_eq!(title_for(Some("fix\nthe login"), "Claude"), "fix the login");
    assert_eq!(title_for(None, "Claude Sonnet"), "Claude Sonnet");
    assert_eq!(title_for(Some("  "), "Gemini"), "Gemini");
    let long = title_for(Some(&"ż".repeat(80)), "x");
    assert_eq!(long.chars().count(), 61);
    assert!(long.ends_with('…'));
}

#[test]
fn add_persists_newest_first_per_project() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub").join("conversations.json");
    let s = ConversationStore::load(path.clone());
    s.add(conv("a", "p1", 1)).unwrap();
    s.add(conv("b", "p2", 2)).unwrap();
    s.add(conv("c", "p1", 3)).unwrap();
    s.add(conv("a", "p1", 4)).unwrap();
    let again = ConversationStore::load(path);
    let ids: Vec<_> = again.recent("p1").into_iter().map(|c| c.id).collect();
    assert_eq!(ids, ["a", "c"]);
    assert_eq!(again.recent("p2").len(), 1);
}

#[test]
fn keeps_at_most_100_and_survives_a_corrupt_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("conversations.json");
    std::fs::write(&path, "{ not json").unwrap();
    let s = ConversationStore::load(path);
    assert!(s.recent("p1").is_empty());
    for i in 0..120 {
        s.add(conv(&i.to_string(), "p1", i)).unwrap();
    }
    assert_eq!(s.recent("p1").len(), MAX_RECENT);
    assert_eq!(s.recent("p1")[0].id, "119");
}

#[test]
fn records_only_conversations_with_messages() {
    let mut info = crate::pty::SessionInfo {
        project_id: "p1".into(),
        agent_id: Some("claude-sonnet".into()),
        conversation_id: Some("c1".into()),
        started_at_ms: 7,
        title: "Claude Sonnet".into(),
        ..Default::default()
    };
    assert!(record_for(&info).is_none());
    info.has_history = true;
    let c = record_for(&info).unwrap();
    assert_eq!((c.id.as_str(), c.started_at_ms), ("c1", 7));
    info.conversation_id = None;
    assert!(record_for(&info).is_none());
}

#[test]
fn ensure_keeps_the_first_title() {
    let dir = tempfile::tempdir().unwrap();
    let s = ConversationStore::load(dir.path().join("c.json"));
    s.add(conv("a", "p1", 1)).unwrap();
    let mut again = conv("a", "p1", 2);
    again.title = "other".into();
    s.ensure(again).unwrap();
    s.ensure(conv("b", "p1", 3)).unwrap();
    let r = s.recent("p1");
    assert_eq!(r.len(), 2);
    assert_eq!(r[1].title, "task a");
}
