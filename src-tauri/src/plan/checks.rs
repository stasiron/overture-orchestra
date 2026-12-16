//! Problems in a plan that the board shows as warnings (English, shown in the UI).

use std::collections::{HashMap, HashSet};

use super::model::Plan;

fn has_cycle_from(
    n: u32,
    deps: &HashMap<u32, Vec<u32>>,
    seen: &mut HashSet<u32>,
    path: &mut Vec<u32>,
) -> bool {
    if path.contains(&n) {
        return true;
    }
    if !seen.insert(n) {
        return false;
    }
    path.push(n);
    let found = deps
        .get(&n)
        .is_some_and(|ds| ds.iter().any(|d| has_cycle_from(*d, deps, seen, path)));
    path.pop();
    found
}

pub fn check_plan(plan: &mut Plan, known_agents: &[String]) {
    let mut warnings = Vec::new();
    let numbers: HashSet<u32> = plan.steps.iter().map(|s| s.number).collect();
    let mut counted = HashSet::new();
    for s in &plan.steps {
        if !counted.insert(s.number) {
            warnings.push(format!("Step {} appears more than once", s.number));
        }
        if let Some(a) = &s.agent_id {
            if !known_agents.contains(a) {
                warnings.push(format!("Step {}: unknown agent \"{a}\"", s.number));
            }
        }
        for d in &s.depends_on {
            if !numbers.contains(d) {
                warnings.push(format!("Step {} depends on missing step {d}", s.number));
            }
        }
    }
    let deps: HashMap<u32, Vec<u32>> = plan
        .steps
        .iter()
        .map(|s| (s.number, s.depends_on.clone()))
        .collect();
    let mut seen = HashSet::new();
    let mut sorted: Vec<u32> = numbers.into_iter().collect();
    sorted.sort_unstable();
    if sorted
        .iter()
        .any(|n| has_cycle_from(*n, &deps, &mut seen, &mut Vec::new()))
    {
        warnings.push("Steps depend on each other in a cycle".into());
    }
    plan.warnings.extend(warnings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::parse_plan;

    fn plan(steps: &str) -> Plan {
        parse_plan(steps, "p", "f")
    }

    fn agents() -> Vec<String> {
        vec!["gemini".into(), "claude-sonnet".into()]
    }

    #[test]
    fn clean_plan_has_no_warnings() {
        let mut p = plan(
            "- [ ] **Step 1:** a\n  - *Agent:* gemini\n- [ ] **Step 2:** b\n  - *Depends on:* 1\n",
        );
        check_plan(&mut p, &agents());
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn unknown_agent_and_missing_step() {
        let mut p = plan("- [ ] **Step 1:** a\n  - *Agent:* codex-x\n  - *Depends on:* 7\n");
        check_plan(&mut p, &agents());
        assert_eq!(
            p.warnings,
            [
                "Step 1: unknown agent \"codex-x\"",
                "Step 1 depends on missing step 7"
            ]
        );
    }

    #[test]
    fn cycle_and_duplicates() {
        let mut p = plan(
            "- [ ] **Step 1:** a\n  - *Depends on:* 3\n- [ ] **Step 2:** b\n  - *Depends on:* 1\n\
             - [ ] **Step 3:** c\n  - *Depends on:* 2\n- [ ] **Step 4:** d\n- [ ] **Step 4:** e\n",
        );
        check_plan(&mut p, &agents());
        assert!(p
            .warnings
            .contains(&"Step 4 appears more than once".to_string()));
        assert!(p
            .warnings
            .contains(&"Steps depend on each other in a cycle".to_string()));
    }

    #[test]
    fn self_dependency_is_a_cycle() {
        let mut p = plan("- [ ] **Step 1:** a\n  - *Depends on:* 1\n");
        check_plan(&mut p, &agents());
        assert_eq!(p.warnings, ["Steps depend on each other in a cycle"]);
    }
}
