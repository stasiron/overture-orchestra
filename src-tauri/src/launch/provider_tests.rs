use super::tests::{cfg, req};
use super::*;
use crate::config::Provider;

#[test]
fn agent_of_a_turned_off_provider_cannot_start() {
    let mut c = cfg();
    c.disabled_providers = vec![Provider::Claude];
    let r = req(Some("claude-sonnet"), ConversationMode::New, None);
    let e = plan_start(&c, &r, None).unwrap_err();
    assert_eq!(e, "Agent claude-sonnet is turned off in Settings");
    let other = req(Some("gemini-neon"), ConversationMode::New, None);
    assert!(plan_start(&c, &other, None).is_ok());
}
