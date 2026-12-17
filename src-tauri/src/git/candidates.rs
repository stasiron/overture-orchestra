//! The default branch and the branches that may be a base.

use std::path::Path;

use super::run::run_git;

const MAX_CANDIDATES: usize = 30;

/// `origin/HEAD` → `main` → `master` → the current branch → the first branch.
pub fn default_branch(repo: &Path, branches: &[String], current: Option<&str>) -> String {
    let has = |b: &str| branches.iter().any(|x| x == b);
    if let Ok(r) = run_git(
        repo,
        &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"],
    ) {
        let name = r.strip_prefix("origin/").unwrap_or(&r).to_string();
        if has(&name) {
            return name;
        }
    }
    ["main", "master"]
        .into_iter()
        .find(|b| has(b))
        .map(str::to_string)
        .or_else(|| current.map(str::to_string))
        .or_else(|| branches.first().cloned())
        .unwrap_or_default()
}

/// Possible bases: the default branch, `develop`, `feat/*`, `fix/*`, `release/*` and plan target branches (local ones, max 30).
pub fn candidates(branches: &[String], default: &str, plan_targets: &[String]) -> Vec<String> {
    let wanted = |b: &str| {
        b == default
            || b == "develop"
            || ["feat/", "fix/", "release/"]
                .iter()
                .any(|p| b.starts_with(p))
            || plan_targets.iter().any(|t| t == b)
    };
    let mut out: Vec<String> = vec![default.to_string()];
    out.extend(
        plan_targets
            .iter()
            .filter(|t| branches.contains(t))
            .cloned(),
    );
    out.extend(branches.iter().filter(|b| wanted(b)).cloned());
    let mut seen = Vec::new();
    out.retain(|b| {
        branches.contains(b) && !seen.contains(b) && {
            seen.push(b.clone());
            true
        }
    });
    out.truncate(MAX_CANDIDATES);
    out
}
