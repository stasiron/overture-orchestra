use overture_orchestra_lib::git::base::BaseSource;
use overture_orchestra_lib::git::conflicts::ConflictState;
use overture_orchestra_lib::git::snapshot::{take_snapshot, SnapshotCache, SnapshotInput};
use overture_orchestra_lib::plan::load_plan;
use overture_orchestra_lib::worktree::WorktreeRecord;

use super::support::{commit, git, repo};

#[test]
fn snapshot_links_bases_tasks_and_merges() {
    let dir = repo();
    let d = dir.path();
    let text = r#"{"version":1,"title":"A","targetBranch":"feat/a","steps":[{"id":1,"title":"Step one","task":"t","agent":"x","dependsOn":[],"files":[]}]}"#;
    let plans = [load_plan(text, "", "a", ".tasks/a.plan.json")];
    let records = [WorktreeRecord {
        project_id: "p".into(),
        plan_id: "a".into(),
        repo: String::new(),
        step: 1,
        branch: "2o/a/step-1".into(),
        base: "feat/a".into(),
        path: "C:/nowhere".into(),
        created_at_ms: 0,
    }];
    git(d, &["merge", "-q", "--no-ff", "-m", "merge b", "feat/b"]);
    commit(d, "after.txt", "x\n");
    let input = SnapshotInput {
        dir: d,
        repo: "",
        records: &records,
        plans: &plans,
        now_ms: 5,
    };
    let cache = SnapshotCache::default();
    let s = take_snapshot(&input, &cache).unwrap();
    let b = |n: &str| s.branches.iter().find(|b| b.name == n).unwrap().clone();

    assert_eq!(
        (s.default_branch.as_str(), s.dirty, s.worktrees.len()),
        ("main", false, 1)
    );
    assert!(b("main").is_current && b("main").base.is_none());
    let step = b("2o/a/step-1");
    assert_eq!(
        (step.base.as_deref(), step.base_source),
        (Some("feat/a"), BaseSource::Registry)
    );
    assert_eq!(
        step.task.as_ref().unwrap().step_title.as_deref(),
        Some("Step one")
    );
    assert_eq!(
        (step.ahead_base, step.conflict.clone()),
        (1, ConflictState::Clean)
    );
    assert!(!step.merged_into_base);
    let fb = b("feat/b");
    assert_eq!(
        (fb.base.as_deref(), fb.merged_into_base, fb.behind_base),
        (Some("main"), true, 2)
    );
    // feat/c sits at an old main commit with nothing of its own: merged (main moved on).
    assert!(b("feat/c").merged_into_base);
    assert_eq!(take_snapshot(&input, &cache).unwrap(), s);
}

/// The first wave often starts before the plan's target branch exists: the registry then keeps the branch
/// that was checked out, but the steps are merged into the target branch.
#[test]
fn a_step_started_before_its_target_branch_is_compared_with_the_target() {
    let dir = repo();
    let d = dir.path();
    let text = r#"{"version":1,"title":"A","targetBranch":"feat/new","steps":[{"id":1,"title":"s","task":"t","agent":"x","dependsOn":[],"files":[],"done":true}]}"#;
    let plans = [load_plan(text, "", "a", ".tasks/a.plan.json")];
    let records = [WorktreeRecord {
        project_id: "p".into(),
        plan_id: "a".into(),
        repo: String::new(),
        step: 1,
        branch: "2o/a/step-1".into(),
        base: "feat/a".into(),
        path: "C:/nowhere".into(),
        created_at_ms: 0,
    }];
    let input = SnapshotInput {
        dir: d,
        repo: "",
        records: &records,
        plans: &plans,
        now_ms: 5,
    };
    let cache = SnapshotCache::default();
    let step = || {
        let s = take_snapshot(&input, &cache).unwrap();
        let b = s.branches.into_iter().find(|b| b.name == "2o/a/step-1");
        let b = b.unwrap();
        (b.base.unwrap(), b.ahead_base, b.merged_into_base)
    };
    assert_eq!(step(), ("feat/a".into(), 1, false));
    git(d, &["checkout", "-q", "-b", "feat/new", "feat/a"]);
    assert_eq!(step(), ("feat/new".into(), 1, false));
    git(d, &["merge", "-q", "--no-ff", "-m", "merge", "2o/a/step-1"]);
    assert_eq!(step(), ("feat/new".into(), 0, true));
}
