use std::path::Path;
use std::sync::Arc;

use super::*;
use crate::config::defaults::default_config;
use crate::config::{Project, Provider};
use crate::git::run_git;
use crate::plan::limits::provider_usage;
use crate::pty::OutputSink;

pub(super) struct NoSink;
impl OutputSink for NoSink {
    fn output(&self, _: &str, _: &str) {}
    fn status(&self, _: &SessionInfo) {}
}

const PLAN: &str = r#"{"version":1,"title":"Login","status":"ready","targetBranch":"main","steps":[
    {"id":1,"title":"a","task":"a","agent":"gemini-neon","effort":"high","dependsOn":[],"files":["a"]},
    {"id":2,"title":"b","task":"b","agent":"gemini-neon","dependsOn":[],"files":["b"]}]}"#;

fn git(d: &Path, args: &[&str]) {
    run_git(d, args).unwrap();
}

/// A project whose repo (`sub` = a submodule folder, "" = the project) has the plan committed,
/// and a config whose agents run `cmd` (always present).
fn setup_in(sub: &str) -> (tempfile::TempDir, AppConfig) {
    let dir = tempfile::tempdir().unwrap();
    let d = &dir.path().join(sub);
    std::fs::create_dir_all(d).unwrap();
    if !sub.is_empty() {
        std::fs::write(
            dir.path().join(".gitmodules"),
            format!("[submodule \"s\"]\n\tpath = {sub}\n"),
        )
        .unwrap();
    }
    git(d, &["init", "-q", "-b", "main"]);
    git(d, &["config", "user.email", "test@example.com"]);
    git(d, &["config", "user.name", "2O test"]);
    std::fs::create_dir_all(d.join(".tasks")).unwrap();
    std::fs::write(d.join(".tasks/login.plan.json"), PLAN).unwrap();
    git(d, &["add", "."]);
    git(d, &["commit", "-q", "-m", "plan"]);
    let mut cfg = default_config();
    for a in &mut cfg.agents {
        a.command = "cmd".into();
        a.args = vec!["/k".into(), "{prompt}".into()];
    }
    cfg.parallel_limits.antigravity = 1;
    cfg.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: dir.path().to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    (dir, cfg)
}

pub(super) fn setup() -> (tempfile::TempDir, AppConfig) {
    setup_in("")
}

pub(super) fn req(plan_id: &str, step: u32, override_limit: bool) -> TaskRequest {
    TaskRequest {
        project_id: "p1".into(),
        plan_id: plan_id.into(),
        step,
        cols: 80,
        rows: 24,
        override_limit,
    }
}

#[test]
fn starts_tasks_until_the_limit_unless_overridden() {
    let (_repo, cfg) = setup();
    let data = tempfile::tempdir().unwrap();
    let sessions = SessionManager::new(Arc::new(NoSink));
    let (usage, registry) = stores(data.path());
    let ctx = context(&sessions, &usage, &registry, data.path());

    let s1 = start_task(&cfg, &ctx, &req("login", 1, false)).unwrap();
    assert_eq!(
        (s1.kind.clone(), s1.step, s1.branch.as_deref()),
        (SessionKind::Task, Some(1), Some("2o/login/step-1"))
    );
    assert!(Path::new(&s1.cwd).join(".tasks/login.plan.json").is_file());
    assert_eq!(s1.effort.as_deref(), Some("high"));
    assert_eq!(
        start_task(&cfg, &ctx, &req("login", 1, false)).unwrap_err(),
        "Step 1 is already running"
    );
    let e = start_task(&cfg, &ctx, &req("login", 2, false)).unwrap_err();
    assert!(e.starts_with("Limit reached"), "{e}");
    let s2 = start_task(&cfg, &ctx, &req("login", 2, true)).unwrap();
    assert_eq!(s2.step, Some(2));
    let usage = provider_usage(&cfg, &sessions);
    let agy = usage.iter().find(|u| u.provider == Provider::Antigravity);
    assert_eq!((agy.unwrap().running, agy.unwrap().limit), (2, 1));
    sessions.kill_all();
}

pub(super) fn stores(data: &Path) -> (UsagePaths, WorktreeRegistry) {
    let usage = UsagePaths {
        settings: None,
        agy_settings: None,
        dir: data.join("status"),
    };
    (usage, WorktreeRegistry::load(data.join("worktrees.json")))
}

pub(super) fn context<'a>(
    sessions: &'a SessionManager,
    usage: &'a UsagePaths,
    registry: &'a WorktreeRegistry,
    data: &Path,
) -> TaskContext<'a> {
    TaskContext {
        sessions,
        usage,
        registry,
        worktree_root: data.join("wt"),
        home: None,
    }
}

#[test]
fn submodule_plan_runs_in_the_submodule_repo() {
    let (_repo, cfg) = setup_in("party-games");
    let data = tempfile::tempdir().unwrap();
    let sessions = SessionManager::new(Arc::new(NoSink));
    let (usage, registry) = stores(data.path());
    let ctx = context(&sessions, &usage, &registry, data.path());
    assert!(start_task(&cfg, &ctx, &req("login", 1, false))
        .unwrap_err()
        .starts_with("Plan not found"));
    let s = start_task(&cfg, &ctx, &req("party-games/login", 1, false)).unwrap();
    assert_eq!(s.plan_id.as_deref(), Some("party-games/login"));
    let wt = data.path().join("wt/p1/party-games/login/step-1");
    assert_eq!(Path::new(&s.cwd), wt);
    assert!(wt.join(".tasks/login.plan.json").is_file());
    sessions.kill_all();
}
