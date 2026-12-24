//! Reading a plan file into a [`Plan`]; a broken file becomes a plan with errors.

use super::model::{Plan, PlanFile};

pub const PLAN_SUFFIX: &str = ".plan.json";
pub const STATUSES: [&str; 4] = ["draft", "ready", "in_progress", "done"];

/// `<slug>.plan.json` → `<slug>`.
pub fn plan_slug(file_name: &str) -> Option<&str> {
    let slug = file_name.strip_suffix(PLAN_SUFFIX)?;
    (!slug.is_empty()).then_some(slug)
}

/// "<slug>" in the project folder, "<repo>/<slug>" in a submodule.
pub fn plan_id(repo: &str, slug: &str) -> String {
    if repo.is_empty() {
        slug.to_string()
    } else {
        format!("{repo}/{slug}")
    }
}

/// Parses the JSON; structure errors only (see `checks` for the rest).
pub fn load_plan(text: &str, repo: &str, slug: &str, file: &str) -> Plan {
    let mut plan = Plan {
        id: plan_id(repo, slug),
        slug: slug.into(),
        repo: repo.into(),
        file: file.into(),
        title: slug.into(),
        ..Default::default()
    };
    let parsed: PlanFile = match serde_json::from_str(text) {
        Ok(p) => p,
        Err(e) => {
            plan.errors.push(format!("Invalid plan file: {e}"));
            return plan;
        }
    };
    if parsed.version != 1 {
        plan.errors.push(format!(
            "Unsupported plan version {} (2O reads version 1)",
            parsed.version
        ));
    }
    if !STATUSES.contains(&parsed.status.as_str()) {
        plan.errors.push(format!(
            "Unknown status \"{}\" (use {})",
            parsed.status,
            STATUSES.join(", ")
        ));
    }
    plan.title = parsed.title;
    plan.status = parsed.status;
    plan.target_branch = parsed.target_branch.filter(|b| !b.trim().is_empty());
    plan.goal = parsed.goal;
    plan.notes = parsed.notes;
    plan.steps = parsed.steps.into_iter().map(Into::into).collect();
    plan.checks = parsed.checks.into_iter().map(Into::into).collect();
    plan.markers = parsed.markers.into_iter().map(Into::into).collect();
    plan
}

#[cfg(test)]
#[path = "load_tests.rs"]
mod tests;
