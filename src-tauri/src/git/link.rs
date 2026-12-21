//! Which plan step a branch belongs to: 2O's worktree registry, else the `2o/<slug>/step-<n>` name.

use serde::Serialize;

use crate::plan::Plan;
use crate::worktree::registry::WorktreeRecord;

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TaskLink {
    pub plan_id: String,
    pub step: u32,
    pub step_title: Option<String>,
    /// The step is marked done (merged) in the main plan file.
    pub done: bool,
}

/// "2o/login/step-3" → ("login", 3).
pub fn parse_task_branch(name: &str) -> Option<(&str, u32)> {
    let rest = name.strip_prefix("2o/")?;
    let (slug, step) = rest.rsplit_once("/step-")?;
    Some((slug, step.parse().ok()?))
}

/// `records` and `plans` belong to the branch's repository.
pub fn task_link(name: &str, records: &[WorktreeRecord], plans: &[Plan]) -> Option<TaskLink> {
    let (plan_id, step) = match records.iter().find(|r| r.branch == name) {
        Some(r) => (r.plan_id.clone(), r.step),
        None => {
            let (slug, step) = parse_task_branch(name)?;
            let plan = plans.iter().find(|p| p.slug == slug);
            (plan.map_or(slug.to_string(), |p| p.id.clone()), step)
        }
    };
    let s = plans
        .iter()
        .find(|p| p.id == plan_id)
        .and_then(|p| p.step(step));
    Some(TaskLink {
        step_title: s.map(|s| s.title.clone()),
        done: s.is_some_and(|s| s.done),
        plan_id,
        step,
    })
}

/// The base of a branch 2O created: its plan's target branch, where the step gets merged. A step started
/// before that branch existed keeps its starting branch in the registry, which counts only until then.
pub fn step_base(
    name: &str,
    records: &[WorktreeRecord],
    plans: &[Plan],
    branches: &[String],
) -> Option<String> {
    let r = records.iter().find(|r| r.branch == name)?;
    let target = plans
        .iter()
        .find(|p| p.id == r.plan_id)
        .and_then(|p| p.target_branch.clone())
        .filter(|t| branches.contains(t));
    Some(target.unwrap_or_else(|| r.base.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::load_plan;

    #[test]
    fn links_by_registry_or_branch_name() {
        let text = r#"{"version":1,"title":"t","steps":[{"id":2,"title":"Login form","task":"t","agent":"a","dependsOn":[],"files":[],"done":true}]}"#;
        let plans = [load_plan(
            text,
            "game",
            "login",
            "game/.tasks/login.plan.json",
        )];
        assert_eq!(parse_task_branch("2o/login/step-2"), Some(("login", 2)));
        assert_eq!(parse_task_branch("feat/login"), None);
        let by_name = task_link("2o/login/step-2", &[], &plans).unwrap();
        assert_eq!(by_name.plan_id, "game/login");
        assert_eq!(by_name.step_title.as_deref(), Some("Login form"));
        assert!(by_name.done);
        let rec = WorktreeRecord {
            project_id: "p".into(),
            plan_id: "game/login".into(),
            repo: "game".into(),
            step: 2,
            branch: "custom-name".into(),
            base: "main".into(),
            path: "C:/wt".into(),
            created_at_ms: 0,
        };
        assert_eq!(task_link("custom-name", &[rec], &plans).unwrap().step, 2);
        assert_eq!(task_link("feat/x", &[], &plans), None);
    }
}
