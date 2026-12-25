//! Errors (block starting steps) and warnings of a plan, in English for the UI.

use std::collections::HashSet;

use super::graph::{ancestors, has_cycle};
use super::markers::{check_markers, wave_count};
use super::model::Plan;
use crate::config::validate::is_kebab_case;
use crate::config::{AgentProfile, AppConfig};

fn step_errors(
    plan: &Plan,
    agents: &[AgentProfile],
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    let ids: HashSet<u32> = plan.steps.iter().map(|s| s.id).collect();
    let mut seen = HashSet::new();
    for s in &plan.steps {
        let n = s.id;
        if !seen.insert(n) {
            errors.push(format!("Step {n} appears more than once"));
        }
        for d in &s.depends_on {
            if *d == n {
                errors.push(format!("Step {n} depends on itself"));
            } else if !ids.contains(d) {
                errors.push(format!("Step {n} depends on missing step {d}"));
            }
        }
        match agents.iter().find(|a| a.id == s.agent_id) {
            None => errors.push(format!("Step {n}: unknown agent \"{}\"", s.agent_id)),
            Some(a) => {
                if let Some(e) = s.effort.as_ref().filter(|e| !a.efforts.contains(e)) {
                    errors.push(format!("Step {n}: agent {} has no level \"{e}\"", a.id));
                }
            }
        }
        if s.files.is_empty() {
            warnings.push(format!("Step {n} lists no files"));
        }
    }
}

fn paths_overlap(a: &str, b: &str) -> bool {
    fn segs(p: &str) -> Vec<&str> {
        p.split(['/', '\\']).filter(|s| !s.is_empty()).collect()
    }
    let (a, b) = (segs(a), segs(b));
    !a.is_empty() && !b.is_empty() && (a.starts_with(&b) || b.starts_with(&a))
}

/// Steps that may run at the same time (neither waits for the other) must not change the same path.
fn overlaps(plan: &Plan, warnings: &mut Vec<String>) {
    let anc = ancestors(plan);
    let open: Vec<_> = plan.steps.iter().filter(|s| !s.done).collect();
    for (i, a) in open.iter().enumerate() {
        for b in &open[i + 1..] {
            let waits = |x: u32, y: u32| anc.get(&x).is_some_and(|s| s.contains(&y));
            if waits(a.id, b.id) || waits(b.id, a.id) {
                continue;
            }
            let shared: Vec<&str> = a
                .files
                .iter()
                .filter(|f| b.files.iter().any(|g| paths_overlap(f, g)))
                .map(String::as_str)
                .collect();
            if !shared.is_empty() {
                warnings.push(format!(
                    "Steps {} and {} can run at the same time but both change {}",
                    a.id,
                    b.id,
                    shared.join(", ")
                ));
            }
        }
    }
}

/// Manual checks: every one needs an `id` and `text`, ids are unique; a live plan should have some.
fn manual_checks(plan: &Plan, errors: &mut Vec<String>, warnings: &mut Vec<String>) {
    let mut seen = HashSet::new();
    for (i, c) in plan.checks.iter().enumerate() {
        if c.id.trim().is_empty() {
            errors.push(format!("Check {} has an empty id", i + 1));
        } else if !seen.insert(c.id.as_str()) {
            errors.push(format!("Check \"{}\" appears more than once", c.id));
        }
        if c.text.trim().is_empty() {
            errors.push(format!("Check \"{}\" has no text", c.id));
        }
    }
    let live = plan.status == "ready" || plan.status == "in_progress";
    if live && plan.checks.is_empty() {
        warnings.push("No manual checks for the human".into());
    }
}

pub fn check_plan(plan: &mut Plan, agents: &[AgentProfile]) {
    if !plan.errors.is_empty() {
        return; // The file did not parse; nothing more to check.
    }
    let (mut errors, mut warnings) = (Vec::new(), Vec::new());
    if !is_kebab_case(&plan.slug) {
        errors.push(format!(
            "Plan file name must be <slug>.plan.json with a kebab-case slug, got \"{}\"",
            plan.slug
        ));
    }
    step_errors(plan, agents, &mut errors, &mut warnings);
    let cycle = has_cycle(plan);
    if cycle {
        errors.push("Steps wait for each other in a cycle".into());
    } else {
        overlaps(plan, &mut warnings);
    }
    manual_checks(plan, &mut errors, &mut warnings);
    check_markers(plan, (!cycle).then(|| wave_count(plan)), &mut errors);
    if plan.target_branch.is_none() {
        warnings.push("The plan has no targetBranch; steps start from the current branch".into());
    }
    plan.errors.extend(errors);
    plan.warnings.extend(warnings);
}

/// Steps whose provider, agent or level is turned off in Settings cannot start.
/// Finished steps are left alone: turning a model off must not break old plans.
pub fn check_switches(plan: &mut Plan, cfg: &AppConfig) {
    if !plan.errors.is_empty() {
        return;
    }
    for s in plan.steps.iter().filter(|s| !s.done && !s.done_in_branch) {
        let agent = cfg.agents.iter().find(|a| a.id == s.agent_id);
        if let Some(why) = agent.and_then(|a| cfg.switched_off(a, s.effort.as_deref())) {
            plan.errors.push(format!("Step {}: {why}", s.id));
        }
    }
}

#[cfg(test)]
#[path = "checks_manual_tests.rs"]
mod manual_tests;
#[cfg(test)]
#[path = "checks_overlap_tests.rs"]
mod overlap_tests;
#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
