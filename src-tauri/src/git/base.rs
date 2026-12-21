//! Which branch a branch starts from: 2O's worktree registry first, else a guess from history.

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;

use super::run::run_git;

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub enum BaseSource {
    /// 2O created the branch: its plan's target branch, else the branch it started from (`link::step_base`).
    Registry,
    /// The closest candidate branch in history.
    Heuristic,
    #[default]
    None,
}

pub use super::candidates::{candidates, default_branch};

/// The base of a branch and how far apart they are.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BaseInfo {
    pub base: Option<String>,
    pub source: BaseSource,
    /// Commits only on the branch.
    pub ahead: u32,
    /// Commits only on the base.
    pub behind: u32,
}

/// For each ref: (commits only in the ref, commits only in `branch`), in one `for-each-ref` call.
pub fn relations(repo: &Path, branch: &str, refs: &[String]) -> HashMap<String, (u32, u32)> {
    let format = format!("--format=%(refname:short)%00%(ahead-behind:refs/heads/{branch})");
    let mut args: Vec<String> = vec!["for-each-ref".into(), format];
    args.extend(refs.iter().map(|r| format!("refs/heads/{r}")));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Ok(out) = run_git(repo, &args) else {
        return HashMap::new();
    };
    out.lines()
        .filter_map(|l| {
            let (name, counts) = l.split_once('\0')?;
            let (a, b) = counts.split_once(' ')?;
            Some((name.to_string(), (a.parse().ok()?, b.parse().ok()?)))
        })
        .collect()
}

/// The registry base if it still exists; else the candidate with the fewest branch-only commits.
/// A candidate that already contains the branch and has more on top is skipped (a child, not a base),
/// unless it is an integration branch (`integration`: the default branch first, then `develop` and
/// plan target branches), which is where a merged branch went. Ties go to the order of `integration`,
/// then of `cands`. The default branch has no base.
pub fn pick_base(
    branch: &str,
    registry: Option<&str>,
    integration: &[String],
    cands: &[String],
    rel: &HashMap<String, (u32, u32)>,
) -> BaseInfo {
    let info = |base: &str, source| {
        let (only_base, only_branch) = rel.get(base).copied().unwrap_or_default();
        BaseInfo {
            base: Some(base.to_string()),
            source,
            ahead: only_branch,
            behind: only_base,
        }
    };
    if integration.first().is_some_and(|d| d == branch) {
        return BaseInfo::default();
    }
    if let Some(r) = registry.filter(|r| *r != branch && rel.contains_key(*r)) {
        return info(r, BaseSource::Registry);
    }
    let mut best: Option<(u32, &String)> = None;
    for c in integration
        .iter()
        .chain(cands)
        .filter(|c| c.as_str() != branch)
    {
        let Some(&(only_c, only_b)) = rel.get(c) else {
            continue;
        };
        if only_b == 0 && only_c > 0 && !integration.contains(c) {
            continue;
        }
        if best.is_none_or(|(n, _)| only_b < n) {
            best = Some((only_b, c));
        }
    }
    best.map_or_else(BaseInfo::default, |(_, c)| info(c, BaseSource::Heuristic))
}

/// `relations` + `pick_base` for one branch.
pub fn detect_base(
    repo: &Path,
    branch: &str,
    registry: Option<&str>,
    cands: &[String],
    integration: &[String],
) -> BaseInfo {
    let mut refs: Vec<String> = integration.iter().chain(cands).cloned().collect();
    refs.extend(registry.map(str::to_string));
    pick_base(
        branch,
        registry,
        integration,
        cands,
        &relations(repo, branch, &refs),
    )
}

#[cfg(test)]
#[path = "base_tests.rs"]
mod tests;
