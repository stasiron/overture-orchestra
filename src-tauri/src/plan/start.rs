//! Whether a plan step may be started now.

use super::model::Plan;

/// `running`: (plan slug, step) of task sessions that are still alive.
/// A dependency counts only when merged (`done`); ticked in its branch is not enough.
pub fn can_start(plan: &Plan, step: u32, running: &[(String, u32)]) -> Result<(), String> {
    let s = plan
        .step(step)
        .ok_or_else(|| format!("Step {step} not found in {}", plan.file))?;
    if s.done {
        return Err(format!("Step {step} is already done"));
    }
    if s.agent_id.is_none() {
        return Err(format!("Step {step} has no agent assigned"));
    }
    if running
        .iter()
        .any(|(slug, n)| slug == &plan.slug && *n == step)
    {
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
    use crate::plan::parse_plan;

    const PLAN: &str = "- [x] **Step 1:** a\n  - *Agent:* gemini\n\
        - [ ] **Step 2:** b\n  - *Agent:* gemini\n  - *Depends on:* 1\n\
        - [ ] **Step 3:** c\n  - *Agent:* gemini\n  - *Depends on:* 2\n\
        - [ ] **Step 4:** d\n";

    fn plan() -> Plan {
        parse_plan(PLAN, "login", ".tasks/TODO-login.md")
    }

    #[test]
    fn ready_step_can_start() {
        assert_eq!(can_start(&plan(), 2, &[]), Ok(()));
    }

    #[test]
    fn each_reason_to_refuse() {
        let p = plan();
        assert_eq!(can_start(&p, 1, &[]).unwrap_err(), "Step 1 is already done");
        assert_eq!(
            can_start(&p, 4, &[]).unwrap_err(),
            "Step 4 has no agent assigned"
        );
        assert_eq!(
            can_start(&p, 3, &[]).unwrap_err(),
            "Step 3 waits for step 2"
        );
        assert!(can_start(&p, 9, &[])
            .unwrap_err()
            .starts_with("Step 9 not found"));
        let running = [("login".to_string(), 2)];
        assert_eq!(
            can_start(&p, 2, &running).unwrap_err(),
            "Step 2 is already running"
        );
        let other = [("other".to_string(), 2)];
        assert_eq!(can_start(&p, 2, &other), Ok(()));
    }

    #[test]
    fn done_in_branch_is_not_enough_for_dependents() {
        let mut p = plan();
        p.steps[1].done_in_branch = true;
        assert_eq!(
            can_start(&p, 3, &[]).unwrap_err(),
            "Step 3 waits for step 2"
        );
        p.steps[1].done = true;
        assert_eq!(can_start(&p, 3, &[]), Ok(()));
    }
}
