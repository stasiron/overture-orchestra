use overture_orchestra_lib::git::cleanup::{cleanup_candidates, run_cleanup, CleanupItem};
use overture_orchestra_lib::git::snapshot::{take_snapshot, SnapshotCache, SnapshotInput};
use overture_orchestra_lib::worktree::{WorktreeRecord, WorktreeRegistry};

use super::support::{commit, git, repo};

fn record(step: u32, path: &str) -> WorktreeRecord {
    WorktreeRecord {
        project_id: "p".into(),
        plan_id: "a".into(),
        repo: String::new(),
        step,
        branch: format!("2o/a/step-{step}"),
        base: "feat/a".into(),
        path: path.into(),
        created_at_ms: 0,
    }
}

#[test]
fn merged_step_branches_go_dirty_worktrees_and_unmerged_branches_stay() {
    let dir = repo();
    let d = dir.path();
    let wts = tempfile::tempdir().unwrap();
    let wt = |n: u32| {
        wts.path()
            .join(format!("s{n}"))
            .to_string_lossy()
            .replace('\\', "/")
    };
    git(d, &["checkout", "-q", "feat/a"]);
    for n in [2, 3] {
        git(
            d,
            &["checkout", "-q", "-b", &format!("2o/a/step-{n}"), "feat/a"],
        );
        commit(d, &format!("s{n}.txt"), "x\n");
        git(d, &["checkout", "-q", "feat/a"]);
    }
    git(d, &["merge", "-q", "--no-ff", "-m", "m1", "2o/a/step-1"]);
    git(d, &["merge", "-q", "--no-ff", "-m", "m2", "2o/a/step-2"]);
    git(d, &["checkout", "-q", "main"]);
    for n in [1, 2] {
        git(
            d,
            &["worktree", "add", "-q", &wt(n), &format!("2o/a/step-{n}")],
        );
    }
    std::fs::write(wts.path().join("s2/notes.txt"), "not committed").unwrap();

    let registry = WorktreeRegistry::load(wts.path().join("worktrees.json"));
    let records: Vec<_> = (1..=3).map(|n| record(n, &wt(n))).collect();
    for r in &records {
        registry.put(r.clone()).unwrap();
    }
    let input = SnapshotInput {
        dir: d,
        repo: "",
        records: &records,
        plans: &[],
        now_ms: 0,
    };
    let snap = take_snapshot(&input, &SnapshotCache::default()).unwrap();
    let cands = cleanup_candidates(&snap);
    let names: Vec<&str> = cands.iter().map(|c| c.branch.as_str()).collect();
    assert_eq!(names, ["2o/a/step-1", "2o/a/step-2"]);

    let mut asked = cands.clone();
    asked.push(CleanupItem {
        branch: "2o/a/step-3".into(),
        base: "feat/a".into(),
        worktree_path: None,
    });
    let out = run_cleanup(d, &snap, &asked, &[], &registry, "p");
    let ok: Vec<bool> = out.iter().map(|r| r.ok).collect();
    assert_eq!(ok, [true, false, false], "{out:?}");
    let left = git(d, &["branch", "--list", "2o/*"]);
    assert!(!left.contains("step-1") && left.contains("step-2") && left.contains("step-3"));
    assert!(!wts.path().join("s1").exists());
    assert!(wts.path().join("s2/notes.txt").exists());
    assert_eq!(registry.for_project("p").len(), 2);
}
