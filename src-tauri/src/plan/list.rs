//! All plans of a project, with steps already ticked in their own worktree.

use std::path::Path;
use std::time::UNIX_EPOCH;

use super::load::{load_plan, plan_slug};
use super::{check_plan, Plan};
use crate::config::AgentProfile;
use crate::worktree::WorktreeRecord;

pub const TASKS_DIR: &str = ".tasks";

fn modified_ms(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

/// Marks steps whose plan copy in the step's worktree is ticked (waiting to be merged).
pub fn mark_done_in_branches(plans: &mut [Plan], worktrees: &[WorktreeRecord]) {
    for wt in worktrees {
        let Some(plan) = plans.iter_mut().find(|p| p.slug == wt.plan_slug) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(Path::new(&wt.path).join(&plan.file)) else {
            continue;
        };
        let copy = load_plan(&text, &plan.repo, &plan.slug, &plan.file);
        let ticked = copy.step(wt.step).is_some_and(|s| s.done);
        if let Some(step) = plan.steps.iter_mut().find(|s| s.id == wt.step) {
            step.done_in_branch = ticked && !step.done;
        }
    }
}

/// Only `.tasks/<slug>.plan.json` directly in the folder; newest first.
pub fn list_plans(
    project: &Path,
    agents: &[AgentProfile],
    worktrees: &[WorktreeRecord],
) -> Vec<Plan> {
    let Ok(entries) = std::fs::read_dir(project.join(TASKS_DIR)) else {
        return vec![];
    };
    let mut plans: Vec<Plan> = entries
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let slug = plan_slug(&name)?.to_string();
            let text = std::fs::read_to_string(e.path()).ok()?;
            let mut plan = load_plan(&text, "", &slug, &format!("{TASKS_DIR}/{name}"));
            check_plan(&mut plan, agents);
            plan.modified_ms = modified_ms(&e.path());
            Some(plan)
        })
        .collect();
    plans.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then(a.slug.cmp(&b.slug)));
    mark_done_in_branches(&mut plans, worktrees);
    plans
}

#[cfg(test)]
mod tests {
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
            plan_slug: "login".into(),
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
    fn project_without_plans() {
        let project = tempfile::tempdir().unwrap();
        assert!(list_plans(project.path(), &[], &[]).is_empty());
    }
}
