use std::path::Path;
use std::sync::Arc;

use super::*;
use crate::config::defaults::{default_config, TASK_PROMPT_TEMPLATE};
use crate::config::Project;
use crate::config::Provider;
use crate::git::run_git;
use crate::plan::limits::provider_usage;
use crate::pty::OutputSink;

struct NoSink;
impl OutputSink for NoSink {
    fn output(&self, _: &str, _: &str) {}
    fn status(&self, _: &SessionInfo) {}
}

const PLAN: &str = r#"{"version":1,"title":"Login","targetBranch":"main","steps":[
    {"id":1,"title":"a","task":"a","agent":"gemini-neon","effort":"high","dependsOn":[],"files":["a"]},
    {"id":2,"title":"b","task":"b","agent":"gemini-neon","dependsOn":[],"files":["b"]}]}"#;

fn git(d: &Path, args: &[&str]) {
    run_git(d, args).unwrap();
}

/// A repo with the plan committed, and a config whose agents run `cmd` (always present).
fn setup() -> (tempfile::TempDir, AppConfig) {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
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
        path: d.to_string_lossy().to_string(),
        color: "#E4572E".into(),
        github_enabled: false,
    });
    (dir, cfg)
}

fn req(step: u32, override_limit: bool) -> TaskRequest {
    TaskRequest {
        project_id: "p1".into(),
        plan_slug: "login".into(),
        step,
        cols: 80,
        rows: 24,
        override_limit,
    }
}

#[test]
fn fills_the_task_prompt() {
    let v = PromptVars {
        step: 3,
        plan_path: "C:/wt/.tasks/TODO-a.md",
        plan_title: "Login",
        project_name: "PG",
        branch: "2o/a/step-3",
    };
    let p = fill_task_prompt(TASK_PROMPT_TEMPLATE, &v);
    assert!(p.starts_with("Wykonaj Krok 3 z planu C:/wt/.tasks/TODO-a.md (\"Login\", projekt PG)"));
    assert!(p.contains("na gałęzi 2o/a/step-3"));
}

#[test]
fn starts_tasks_until_the_limit_unless_overridden() {
    let (_repo, cfg) = setup();
    let data = tempfile::tempdir().unwrap();
    let sessions = SessionManager::new(Arc::new(NoSink));
    let usage = UsagePaths {
        settings: None,
        dir: data.path().join("status"),
    };
    let registry = WorktreeRegistry::load(data.path().join("worktrees.json"));
    let ctx = TaskContext {
        sessions: &sessions,
        usage: &usage,
        registry: &registry,
        worktree_root: data.path().join("wt"),
    };

    let s1 = start_task(&cfg, &ctx, &req(1, false)).unwrap();
    assert_eq!(
        (s1.kind.clone(), s1.step, s1.branch.as_deref()),
        (SessionKind::Task, Some(1), Some("2o/login/step-1"))
    );
    assert!(Path::new(&s1.cwd).join(".tasks/login.plan.json").is_file());
    assert_eq!(
        start_task(&cfg, &ctx, &req(1, false)).unwrap_err(),
        "Step 1 is already running"
    );
    let e = start_task(&cfg, &ctx, &req(2, false)).unwrap_err();
    assert!(e.starts_with("Limit reached"), "{e}");
    let s2 = start_task(&cfg, &ctx, &req(2, true)).unwrap();
    assert_eq!(s2.step, Some(2));
    let usage = provider_usage(&cfg, &sessions);
    let agy = usage
        .iter()
        .find(|u| u.provider == Provider::Antigravity)
        .unwrap();
    assert_eq!((agy.running, agy.limit), (2, 1));
    sessions.kill_all();
}
