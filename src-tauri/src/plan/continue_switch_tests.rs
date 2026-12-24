//! "Continue step N conversation" with the step's agent or level switched off.

use serde_json::{from_value, json};

use super::continue_step::{plan_continue, ContinueRequest};
use super::load_plan;
use crate::config::defaults::default_config;
use crate::config::{AppConfig, Project};
use crate::usage::UsagePaths;

const PLAN: &str = r#"{"version":1,"title":"t","status":"ready","steps":[
    {"id":3,"title":"s","task":"t","agent":"claude-opus","effort":"max","dependsOn":[],"files":[]}]}"#;

/// Continues step 3 (claude-opus, level max) that already has a conversation.
fn continue_error(cfg: &AppConfig) -> Option<String> {
    let dir = tempfile::tempdir().unwrap();
    let worktree = from_value(json!({
        "projectId": "p1", "planId": "stage-5", "repo": "", "step": 3,
        "branch": "2o/stage-5/step-3", "base": "main", "path": dir.path(), "createdAtMs": 1,
    }))
    .unwrap();
    let record = from_value(json!({
        "tsMs": 1, "sessionId": "s1", "projectId": "p1", "agentId": "claude-opus",
        "kind": "task", "planId": "stage-5", "step": 3, "title": "Step 3",
        "event": "started", "conversationId": "c-1", "cwd": dir.path(),
    }))
    .unwrap();
    let usage = UsagePaths {
        settings: None,
        agy_settings: None,
        dir: dir.path().join("status"),
    };
    let req = ContinueRequest {
        project_id: "p1".into(),
        plan_id: "stage-5".into(),
        step: 3,
    };
    let plan = load_plan(PLAN, "", "stage-5", "f");
    plan_continue(
        cfg,
        &usage,
        None,
        &req,
        Some(&worktree),
        &[record],
        plan.step(3),
    )
    .err()
}

#[test]
fn step_conversation_of_a_switched_off_model_or_level_stays_closed() {
    let mut c = default_config();
    c.agents.iter_mut().for_each(|a| a.command = "cmd".into());
    c.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: std::env::temp_dir().to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    assert_eq!(continue_error(&c), None);
    let i = c.agents.iter().position(|a| a.id == "claude-opus").unwrap();
    c.agents[i].disabled_efforts = vec!["max".into()];
    assert_eq!(
        continue_error(&c).as_deref(),
        Some("Level \"max\" of Claude Opus is turned off in Settings → Agents")
    );
    c.agents[i].enabled = false;
    assert_eq!(
        continue_error(&c).as_deref(),
        Some("Agent \"Claude Opus\" is turned off in Settings → Agents")
    );
}

#[test]
fn continue_recomputes_skills_fresh_from_rules_and_board() {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let teach = home.path().join(".claude/skills/teach/SKILL.md");
    std::fs::create_dir_all(teach.parent().unwrap()).unwrap();
    std::fs::write(&teach, "---\nname: teach\ndescription: t\n---\n").unwrap();
    let mut c = default_config();
    c.agents.iter_mut().for_each(|a| a.command = "cmd".into());
    c.projects.push(Project {
        id: "p1".into(),
        name: "P".into(),
        path: dir.path().to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    c.skill_rules = vec![serde_json::from_str(r#"{"states":{"teach":"off"}}"#).unwrap()];
    let wt = from_value(json!({
        "projectId": "p1", "planId": "stage-5", "repo": "", "step": 3,
        "branch": "2o/stage-5/step-3", "base": "main", "path": dir.path(), "createdAtMs": 1,
    }))
    .unwrap();
    let rec = from_value(json!({
        "tsMs": 1, "sessionId": "s1", "projectId": "p1", "agentId": "claude-opus",
        "kind": "task", "planId": "stage-5", "step": 3, "title": "Step 3",
        "event": "started", "conversationId": "c-1", "cwd": dir.path(),
    }))
    .unwrap();
    let usage = UsagePaths {
        settings: None,
        agy_settings: None,
        dir: dir.path().join("status"),
    };
    let req = ContinueRequest {
        project_id: "p1".into(),
        plan_id: "stage-5".into(),
        step: 3,
    };
    let (_, meta) =
        plan_continue(&c, &usage, Some(home.path()), &req, Some(&wt), &[rec], None).unwrap();
    assert_eq!(meta.skills.states["teach"], crate::config::SkillState::Off);
}
