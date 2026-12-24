use super::tests::{cfg, req};
use super::*;
use crate::config::{AgentProfile, Provider};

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

fn sonnet(c: &mut AppConfig) -> &mut AgentProfile {
    let agent = c.agents.iter_mut().find(|a| a.id == "claude-sonnet");
    agent.unwrap()
}

#[test]
fn switched_off_model_cannot_start_or_resume() {
    let mut c = cfg();
    sonnet(&mut c).enabled = false;
    let resume = ConversationMode::Resume { id: "c-1".into() };
    for mode in [ConversationMode::New, ConversationMode::Continue, resume] {
        let e = plan_start(&c, &req(Some("claude-sonnet"), mode, None), None).unwrap_err();
        assert_eq!(
            e,
            "Agent \"Claude Sonnet\" is turned off in Settings → Agents"
        );
    }
}

#[test]
fn switched_off_level_cannot_start_and_the_default_moves_to_an_active_one() {
    let mut c = cfg();
    sonnet(&mut c).disabled_efforts = vec!["medium".into()];
    let mut r = req(Some("claude-sonnet"), ConversationMode::New, None);
    let (spec, meta) = plan_start(&c, &r, None).unwrap();
    assert!(spec.args.windows(2).any(|w| w == ["--effort", "low"]));
    assert_eq!(meta.effort.as_deref(), Some("low"));
    r.effort = Some("medium".into());
    let e = plan_start(&c, &r, None).unwrap_err();
    assert_eq!(
        e,
        "Level \"medium\" of Claude Sonnet is turned off in Settings → Agents"
    );
}

#[test]
fn switched_off_model_cannot_start_in_a_branch_folder() {
    let mut c = cfg();
    sonnet(&mut c).enabled = false;
    let dir = tempfile::tempdir().unwrap();
    let usage = UsagePaths {
        settings: None,
        agy_settings: None,
        dir: dir.path().join("status"),
    };
    let start = FolderStart {
        project_id: "p1",
        agent_id: Some("claude-sonnet"),
        cwd: dir.path(),
        branch: None,
        title: "Fix".into(),
        conversation: ConversationMode::New,
        keep_id: None,
        effort: None,
        skills: Default::default(),
        cols: 80,
        rows: 24,
    };
    let e = plan_in_folder(&c, &usage, &start).unwrap_err();
    assert!(e.contains("is turned off in Settings → Agents"), "{e}");
}
