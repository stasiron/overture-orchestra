//! Which branch a branch starts from: 2O's worktree registry first, else a guess from history.

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;

use super::run::{run_git, run_git_status};

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BaseSource {
    /// 2O created the branch from this base (worktree registry).
    Registry,
    /// The closest candidate branch in history.
    Heuristic,
    #[default]
    None,
}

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

fn is_ancestor(repo: &Path, a: &str, b: &str) -> bool {
    matches!(
        run_git_status(repo, &["merge-base", "--is-ancestor", a, b]),
        Ok((0, _, _))
    )
}

fn count(repo: &Path, range: &str) -> Option<u32> {
    run_git(repo, &["rev-list", "--count", range])
        .ok()?
        .parse()
        .ok()
}

/// The base of `branch`. The default branch has none. Heuristic: the candidate with the fewest
/// commits of `branch` on top of it, skipping candidates that already contain `branch` (unless at the
/// same commit); ties go to the default branch, then to the order of `cands` (plan targets first).
pub fn detect_base(
    repo: &Path,
    branch: &str,
    registry: Option<&str>,
    cands: &[String],
    default: &str,
    heads: &HashMap<String, String>,
) -> (Option<String>, BaseSource) {
    if branch == default {
        return (None, BaseSource::None);
    }
    if let Some(base) = registry.filter(|b| heads.contains_key(*b) && *b != branch) {
        return (Some(base.to_string()), BaseSource::Registry);
    }
    let mut best: Option<(u32, &String)> = None;
    for c in cands.iter().filter(|c| c.as_str() != branch) {
        let same = heads.get(c) == heads.get(branch);
        if !same && is_ancestor(repo, branch, c) {
            continue;
        }
        let Some(n) = count(repo, &format!("{c}..{branch}")) else {
            continue;
        };
        if best.is_none_or(|(m, _)| n < m) {
            best = Some((n, c));
        }
    }
    match best {
        Some((_, c)) => (Some(c.clone()), BaseSource::Heuristic),
        None => (None, BaseSource::None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_are_filtered_ordered_and_unique() {
        let b: Vec<String> = [
            "main",
            "feat/a",
            "2o/a/step-1",
            "develop",
            "wip",
            "release/1",
        ]
        .map(String::from)
        .to_vec();
        let c = candidates(&b, "main", &["wip".into(), "gone".into()]);
        assert_eq!(c, ["main", "wip", "feat/a", "develop", "release/1"]);
    }
}
