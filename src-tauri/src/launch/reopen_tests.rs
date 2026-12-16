use super::tests::{cfg, req};
use super::*;

#[test]
fn reopening_a_conversation_without_messages_keeps_its_id() {
    let r = req(Some("claude-sonnet"), ConversationMode::New, None);
    let (_, mut meta) = plan_start(&cfg(), &r, Some("u-1")).unwrap();
    assert!(!meta.has_history);
    assert_eq!(
        reopen_mode(&meta),
        (ConversationMode::New, Some("u-1".into()))
    );
    meta.has_history = true;
    let resume = ConversationMode::Resume { id: "u-1".into() };
    assert_eq!(reopen_mode(&meta), (resume, None));
    meta.conversation_id = None;
    assert_eq!(reopen_mode(&meta), (ConversationMode::Continue, None));
    meta.agent_id = None;
    assert_eq!(reopen_mode(&meta), (ConversationMode::New, None));
}

#[test]
fn a_prompt_or_a_resume_means_history() {
    let r = req(Some("claude-sonnet"), ConversationMode::New, Some("go"));
    assert!(plan_start(&cfg(), &r, Some("u")).unwrap().1.has_history);
    let r = req(Some("gemini"), ConversationMode::Continue, None);
    assert!(plan_start(&cfg(), &r, None).unwrap().1.has_history);
    let r = req(None, ConversationMode::New, Some("  "));
    assert!(!plan_start(&cfg(), &r, None).unwrap().1.has_history);
}
