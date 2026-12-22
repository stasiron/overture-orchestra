use std::sync::Arc;

use super::tests::{context, req, setup, stores, NoSink};
use super::*;
use crate::config::Provider;

/// Starts step 1 (gemini-neon, level high), expects a refusal and no worktree left behind.
fn refusal(cfg: &AppConfig) -> String {
    let data = tempfile::tempdir().unwrap();
    let sessions = SessionManager::new(Arc::new(NoSink));
    let (usage, registry) = stores(data.path());
    let ctx = context(&sessions, &usage, &registry, data.path());
    let e = start_task(cfg, &ctx, &req("login", 1, false)).unwrap_err();
    assert!(sessions.list().is_empty());
    assert!(!data.path().join("wt").exists());
    e
}

#[test]
fn step_of_a_switched_off_provider_model_or_level_does_not_start() {
    let (_repo, mut cfg) = setup();
    let i = cfg.agents.iter().position(|a| a.id == "gemini-neon");
    let i = i.unwrap();
    let label = cfg.agents[i].label.clone();
    cfg.agents[i].disabled_efforts = vec!["high".into()];
    assert_eq!(
        refusal(&cfg),
        format!("Level \"high\" of {label} is turned off in Settings → Agents")
    );
    cfg.agents[i].enabled = false;
    assert_eq!(
        refusal(&cfg),
        format!("Agent \"{label}\" is turned off in Settings → Agents")
    );
    cfg.disabled_providers = vec![Provider::Antigravity];
    assert_eq!(refusal(&cfg), "Agent gemini-neon is turned off in Settings");
}
