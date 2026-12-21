use super::*;
use crate::config::defaults::default_config;
use crate::config::Project;
use crate::history::HistoryEvent;
use crate::plan::load_plan;

const PLAN: &str = r#"{"version":1,"title":"t","status":"ready","steps":[
    {"id":3,"title":"s","task":"t","agent":"claude-opus","effort":"max","dependsOn":[],"files":[]}]}"#;

fn cfg() -> AppConfig {
    let mut c = default_config();
    for a in &mut c.agents {
        a.command = "cmd".into();
    }
    c.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: std::env::temp_dir().to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
    });
    c
}

fn usage() -> UsagePaths {
    UsagePaths {
        settings: Some("C:/2o/s.json".into()),
        agy_settings: Some("C:/2o/a.json".into()),
        dir: "C:/2o/status".into(),
    }
}

fn req() -> ContinueRequest {
    ContinueRequest {
        project_id: "p1".into(),
        plan_id: "stage-5".into(),
        step: 3,
    }
}

fn wt(path: &Path) -> WorktreeRecord {
    WorktreeRecord {
        project_id: "p1".into(),
        plan_id: "stage-5".into(),
        repo: String::new(),
        step: 3,
        branch: "2o/stage-5/step-3".into(),
        base: "main".into(),
        path: path.to_string_lossy().to_string(),
        created_at_ms: 1,
    }
}

/// A record of step 3 by `agent` in `cwd`.
fn rec(ts: u64, session: &str, agent: &str, conv: Option<&str>, cwd: &Path) -> HistoryRecord {
    HistoryRecord {
        ts_ms: ts,
        session_id: session.into(),
        project_id: "p1".into(),
        agent_id: Some(agent.into()),
        kind: SessionKind::Task,
        plan_id: Some("stage-5".into()),
        step: Some(3),
        title: "Step 3".into(),
        event: HistoryEvent::Started,
        exit_code: None,
        conversation_id: conv.map(String::from),
        cwd: Some(cwd.to_string_lossy().to_string()),
        input_tokens: None,
        output_tokens: None,
        model: None,
    }
}

#[test]
fn picks_the_latest_conversation_of_the_step_in_its_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let here = dir.path();
    let mut other_step = rec(900, "s9", "claude-opus", Some("c-9"), here);
    other_step.step = Some(4);
    let mut exited = rec(500, "s2", "claude-opus", None, here);
    exited.event = HistoryEvent::Exited;
    let records = [
        rec(100, "s1", "claude-opus", Some("c-1"), here),
        rec(300, "s2", "claude-opus", Some("c-2"), here),
        exited,
        other_step,
        rec(950, "s5", "claude-opus", None, Path::new("C:/elsewhere")),
    ];
    let last = last_conversation(&records, &req(), here).unwrap();
    assert_eq!(last.session_id, "s2");
    // The exited record lacks the id; an earlier record of the same session knew it.
    assert_eq!(last.conversation_id.as_deref(), Some("c-2"));
    assert!(last_conversation(&records[3..], &req(), here).is_none());
}

#[test]
fn claude_resumes_by_id_in_the_worktree_as_the_same_step() {
    let dir = tempfile::tempdir().unwrap();
    let records = [rec(100, "s1", "claude-opus", Some("c-1"), dir.path())];
    let plan = load_plan(PLAN, "", "stage-5", ".tasks/stage-5.plan.json");
    let w = wt(dir.path());
    let (spec, meta) =
        plan_continue(&cfg(), &usage(), &req(), Some(&w), &records, plan.step(3)).unwrap();
    assert_eq!(spec.cwd, dir.path());
    assert!(spec.args.windows(2).any(|w| w == ["--resume", "c-1"]));
    assert!(spec.args.windows(2).any(|w| w == ["--effort", "max"]));
    assert_eq!(spec.args.last().map(String::as_str), Some("C:/2o/s.json"));
    assert_eq!(meta.kind, SessionKind::Task);
    assert_eq!(meta.plan_id.as_deref(), Some("stage-5"));
    assert_eq!(meta.step, Some(3));
    assert_eq!(meta.branch.as_deref(), Some("2o/stage-5/step-3"));
    assert_eq!(meta.conversation_id.as_deref(), Some("c-1"));
    assert!(meta.title.starts_with("Step 3 · "));
}

#[test]
fn antigravity_continues_the_latest_conversation_in_the_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let records = [rec(100, "s1", "gemini-neon", None, dir.path())];
    let plan = load_plan(PLAN, "", "stage-5", ".tasks/stage-5.plan.json");
    let w = wt(dir.path());
    let (spec, meta) =
        plan_continue(&cfg(), &usage(), &req(), Some(&w), &records, plan.step(3)).unwrap();
    assert!(spec.args.iter().any(|a| a == "--continue"));
    // The plan's level belongs to the step's agent (Claude Opus), not to this one.
    assert!(!spec.args.iter().any(|a| a == "max"));
    assert_eq!(meta.agent_id.as_deref(), Some("gemini-neon"));
    assert_eq!(meta.conversation_id, None);
}

#[test]
fn without_history_there_is_nothing_to_continue() {
    let dir = tempfile::tempdir().unwrap();
    let w = wt(dir.path());
    let err = plan_continue(&cfg(), &usage(), &req(), Some(&w), &[], None).unwrap_err();
    assert_eq!(err, "No conversation of step 3 in 2O's history");
}

#[test]
fn without_a_worktree_there_is_nothing_to_continue() {
    let dir = tempfile::tempdir().unwrap();
    let records = [rec(100, "s1", "claude-opus", Some("c-1"), dir.path())];
    let expected = "Step 3 has no worktree; run the step instead";
    let err = plan_continue(&cfg(), &usage(), &req(), None, &records, None).unwrap_err();
    assert_eq!(err, expected);
    let gone = wt(&dir.path().join("removed"));
    let err = plan_continue(&cfg(), &usage(), &req(), Some(&gone), &records, None).unwrap_err();
    assert_eq!(err, expected);
}
