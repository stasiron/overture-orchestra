//! Removing merged `2o/*` step branches and their worktrees: safe git commands only
//! (`git worktree remove` without `--force`, `git branch -d`), and only what the snapshot still offers.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::run::run_git;
use super::snapshot::RepoSnapshot;
use crate::worktree::WorktreeRegistry;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CleanupItem {
    pub branch: String,
    /// The branch it was merged into.
    #[serde(default)]
    pub base: String,
    pub worktree_path: Option<String>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CleanupResult {
    pub branch: String,
    pub ok: bool,
    pub message: String,
}

/// Step branches (`2o/*`) merged into their base, not checked out in the repository folder.
pub fn cleanup_candidates(s: &RepoSnapshot) -> Vec<CleanupItem> {
    s.branches
        .iter()
        .filter(|b| b.name.starts_with("2o/") && b.merged_into_base && !b.is_current)
        .filter_map(|b| Some((b, b.base.clone()?)))
        .map(|(b, base)| CleanupItem {
            branch: b.name.clone(),
            base,
            worktree_path: b.worktree_path.clone(),
        })
        .collect()
}

fn remove_one(dir: &Path, item: &CleanupItem, busy: &[String]) -> Result<String, String> {
    if let Some(path) = &item.worktree_path {
        if busy.iter().any(|b| same_path(b, path)) {
            return Err("A task session is still running in its worktree".into());
        }
        // Refuses (and changes nothing) when the worktree has uncommitted or untracked files.
        run_git(dir, &["worktree", "remove", path]).map_err(|e| e.to_string())?;
    }
    // `branch -d` accepts a branch merged into its upstream; the base becomes that upstream.
    let upstream = format!("--set-upstream-to={}", item.base);
    run_git(dir, &["branch", "--quiet", &upstream, &item.branch]).map_err(|e| e.to_string())?;
    run_git(dir, &["branch", "-d", &item.branch]).map_err(|e| e.to_string())?;
    Ok(match &item.worktree_path {
        Some(p) => format!("Removed the branch and its worktree {p}"),
        None => "Removed the branch".into(),
    })
}

fn same_path(a: &str, b: &str) -> bool {
    let norm = |p: &str| p.replace('\\', "/").trim_end_matches('/').to_lowercase();
    norm(a) == norm(b)
}

/// Each requested item that is still a candidate in `fresh`; one failure does not stop the rest.
/// `busy`: working folders of live task sessions.
pub fn run_cleanup(
    dir: &Path,
    fresh: &RepoSnapshot,
    items: &[CleanupItem],
    busy: &[String],
    registry: &WorktreeRegistry,
    project_id: &str,
) -> Vec<CleanupResult> {
    let allowed = cleanup_candidates(fresh);
    items
        .iter()
        .map(|item| {
            let result = match allowed.iter().find(|c| c.branch == item.branch) {
                None => Err("Not merged into its base (anymore); left alone".to_string()),
                Some(c) => remove_one(dir, c, busy)
                    .and_then(|msg| registry.remove(project_id, &c.branch).map(|_| msg)),
            };
            CleanupResult {
                branch: item.branch.clone(),
                ok: result.is_ok(),
                message: result.unwrap_or_else(|e| e),
            }
        })
        .collect()
}
