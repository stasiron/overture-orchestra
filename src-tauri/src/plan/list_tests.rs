use super::*;
use crate::config::defaults::default_agents;

const PLAN: &str = r#"{"version":1,"title":"Login","targetBranch":"main","steps":[
    {"id":1,"title":"a","task":"a","agent":"ghost","dependsOn":[],"files":["a"]},
    {"id":2,"title":"b","task":"b","agent":"claude-sonnet","dependsOn":[],"files":["b"]}]}"#;

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::create_dir_all(dir.join(TASKS_DIR)).unwrap();
    std::fs::write(dir.join(TASKS_DIR).join(name), text).unwrap();
}

#[test]
fn lists_only_plan_files_and_marks_branch_progress() {
    let project = tempfile::tempdir().unwrap();
    write(project.path(), "login.plan.json", PLAN);
    write(project.path(), "TODO-old.md", "- [ ] **Step 1:** x\n");
    std::fs::create_dir_all(project.path().join(".tasks/archive/x.plan.json")).unwrap();
    let wt = tempfile::tempdir().unwrap();
    write(
        wt.path(),
        "login.plan.json",
        &PLAN.replacen(r#""files":["a"]"#, r#""files":["a"],"done":true"#, 1),
    );
    let record = WorktreeRecord {
        project_id: "p1".into(),
        plan_id: "login".into(),
        repo: String::new(),
        step: 1,
        branch: "2o/login/step-1".into(),
        base: "main".into(),
        path: wt.path().to_string_lossy().to_string(),
        created_at_ms: 0,
    };
    let plans = list_plans(project.path(), &default_agents(), &[record]);
    assert_eq!(plans.len(), 1);
    let p = &plans[0];
    assert_eq!(
        (p.id.as_str(), p.file.as_str()),
        ("login", ".tasks/login.plan.json")
    );
    assert!(p.modified_ms > 0);
    assert_eq!(p.errors, ["Step 1: unknown agent \"ghost\""]);
    assert!(p.steps[0].done_in_branch && !p.steps[0].done);
    assert!(!p.steps[1].done_in_branch);
}

#[test]
fn reads_plans_of_submodules() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(
        project.path().join(".gitmodules"),
        "[submodule \"pg\"]\n\tpath = party-games\n",
    )
    .unwrap();
    write(&project.path().join("party-games"), "login.plan.json", PLAN);
    let plans = list_plans(project.path(), &default_agents(), &[]);
    let p = &plans[0];
    assert_eq!(
        (p.id.as_str(), p.repo.as_str()),
        ("party-games/login", "party-games")
    );
    assert_eq!(p.file, "party-games/.tasks/login.plan.json");
}

#[test]
fn project_without_plans() {
    let project = tempfile::tempdir().unwrap();
    assert!(list_plans(project.path(), &[], &[]).is_empty());
}

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn warns_when_the_plan_is_not_committed_in_its_target_branch() {
    let project = tempfile::tempdir().unwrap();
    let p = project.path();
    git(p, &["init", "-q", "-b", "main"]);
    std::fs::write(p.join("readme.txt"), "x").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "init"]);
    let ready = PLAN.replacen(
        r#""title":"Login","#,
        r#""title":"Login","status":"ready","#,
        1,
    );
    write(p, "login.plan.json", &ready);
    let warned = |plans: &[Plan]| {
        plans[0]
            .warnings
            .iter()
            .any(|w| w.contains("not committed"))
    };
    let agents = default_agents();
    assert!(warned(&list_plans(p, &agents, &[])));
    assert_eq!(
        committed_in(p, "main", ".tasks/login.plan.json"),
        Some(false)
    );
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "plan"]);
    assert!(!warned(&list_plans(p, &agents, &[])));
    assert_eq!(
        committed_in(p, "no-such-branch", ".tasks/login.plan.json"),
        None
    );
    write(
        p,
        "login.plan.json",
        &ready.replacen("main", "feat/login", 1),
    );
    let missing = |plans: &[Plan]| {
        let w = plans[0].warnings.join("\n");
        w.contains("`feat/login` does not exist")
    };
    assert!(missing(&list_plans(p, &agents, &[])));
    git(p, &["branch", "feat/login"]);
    assert!(!missing(&list_plans(p, &agents, &[])));
}
