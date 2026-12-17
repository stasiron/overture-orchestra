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
    let r = req(Some("gemini-neon"), ConversationMode::Continue, None);
    assert!(plan_start(&cfg(), &r, None).unwrap().1.has_history);
    let r = req(None, ConversationMode::New, Some("  "));
    assert!(!plan_start(&cfg(), &r, None).unwrap().1.has_history);
}

#[test]
fn claude_and_agy_get_their_own_status_line_settings() {
    let usage = crate::usage::UsagePaths {
        settings: Some("C:/2o/s.json".into()),
        agy_settings: Some("C:/2o/a.json".into()),
        dir: "C:/2o/status".into(),
    };
    let r = req(Some("claude-sonnet"), ConversationMode::New, None);
    let (mut spec, meta) = plan_start(&cfg(), &r, None).unwrap();
    add_status_line(&mut spec, meta.provider.as_ref(), &usage);
    assert!(spec
        .args
        .ends_with(&["--settings".into(), "C:/2o/s.json".into()]));
    let r = req(Some("gemini-neon"), ConversationMode::New, None);
    let (mut spec, meta) = plan_start(&cfg(), &r, None).unwrap();
    add_status_line(&mut spec, meta.provider.as_ref(), &usage);
    assert!(spec
        .args
        .ends_with(&["--settings".into(), "C:/2o/a.json".into()]));
    let before = spec.args.clone();
    add_status_line(&mut spec, None, &usage);
    assert_eq!(spec.args, before);
}
