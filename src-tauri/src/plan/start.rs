//! Whether a plan step may be started now.

use super::limits::ORCHESTRATOR_WORKING;
use super::model::Plan;

/// `running`: (plan id, step) of task sessions that are still alive.
/// `orchestrator_working`: the project's orchestrator session is `running`; it may still be merging.
/// A dependency counts only when merged (`done`); done in its branch is not enough.
pub fn can_start(
    plan: &Plan,
    step: u32,
    running: &[(String, u32)],
    orchestrator_working: bool,
) -> Result<(), String> {
    if orchestrator_working {
        return Err(ORCHESTRATOR_WORKING.into());
    }
    if !plan.errors.is_empty() {
        return Err(format!("{} has errors; fix the plan file first", plan.file));
    }
    if plan.status == "draft" {
        return Err(format!(
            "{} is a draft; set \"status\": \"ready\" when its steps may start",
            plan.file
        ));
    }
    let s = plan
        .step(step)
        .ok_or_else(|| format!("Step {step} not found in {}", plan.file))?;
    if s.done {
        return Err(format!("Step {step} is already done"));
    }
    if running.iter().any(|(id, n)| id == &plan.id && *n == step) {
        return Err(format!("Step {step} is already running"));
    }
    for d in &s.depends_on {
        if !plan.step(*d).is_some_and(|x| x.done) {
            return Err(format!("Step {step} waits for step {d}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::load::load_plan;

    fn step(id: u32, deps: &str, done: bool) -> String {
        format!(
            r#"{{"id":{id},"title":"s","task":"t","agent":"a","dependsOn":[{deps}],"files":[],"done":{done}}}"#
        )
    }

    fn plan() -> Plan {
        let steps = [step(1, "", true), step(2, "1", false), step(3, "2", false)].join(",");
        let text = format!(r#"{{"version":1,"title":"t","status":"ready","steps":[{steps}]}}"#);
        load_plan(&text, "", "login", ".tasks/login.plan.json")
    }

    #[test]
    fn ready_step_can_start() {
        assert_eq!(can_start(&plan(), 2, &[], false), Ok(()));
    }

    #[test]
    fn each_reason_to_refuse() {
        let p = plan();
        assert_eq!(
            can_start(&p, 1, &[], false).unwrap_err(),
            "Step 1 is already done"
        );
        assert_eq!(
            can_start(&p, 3, &[], false).unwrap_err(),
            "Step 3 waits for step 2"
        );
        assert!(can_start(&p, 9, &[], false)
            .unwrap_err()
            .starts_with("Step 9 not found"));
        let running = [("login".to_string(), 2)];
        assert_eq!(
            can_start(&p, 2, &running, false).unwrap_err(),
            "Step 2 is already running"
        );
        let other = [("other".to_string(), 2)];
        assert_eq!(can_start(&p, 2, &other, false), Ok(()));
        let mut broken = plan();
        broken.errors.push("x".into());
        assert_eq!(
            can_start(&broken, 2, &[], false).unwrap_err(),
            ".tasks/login.plan.json has errors; fix the plan file first"
        );
        let mut draft = plan();
        draft.status = "draft".into();
        assert!(can_start(&draft, 2, &[], false)
            .unwrap_err()
            .contains("is a draft"));
    }

    #[test]
    fn orchestrator_working_holds_every_step() {
        assert_eq!(
            can_start(&plan(), 2, &[], true).unwrap_err(),
            "The orchestrator is still working; wait until it finishes"
        );
    }

    #[test]
    fn done_in_branch_is_not_enough_for_dependents() {
        let mut p = plan();
        p.steps[1].done_in_branch = true;
        assert_eq!(
            can_start(&p, 3, &[], false).unwrap_err(),
            "Step 3 waits for step 2"
        );
        p.steps[1].done = true;
        assert_eq!(can_start(&p, 3, &[], false), Ok(()));
    }
}
