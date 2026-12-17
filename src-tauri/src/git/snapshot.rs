//! The Git tab's picture of one repository: branches with bases, distances, tasks and conflicts.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use super::base::{candidates, default_branch, detect_base, BaseInfo};
use super::branches::list_branches;
use super::conflicts::{merge_conflicts, ConflictState};
use super::link::task_link;
use super::run::{run_git, GitError};
use super::siblings::{add_sibling_conflicts, PairCache};
pub use super::snapshot_types::{BranchInfo, RepoSnapshot, SnapshotInput};
use super::worktrees::{list_worktrees, uncommitted};

/// Per repository: base and conflict per branch, kept while the branch, its candidates and its registry
/// base stay the same; and conflicts between sibling branches, kept while both heads stay the same.
#[derive(Default)]
pub struct SnapshotCache(
    Mutex<HashMap<String, RepoCache>>,
    Mutex<HashMap<String, PairCache>>,
);

type RepoCache = HashMap<String, (BaseInfo, ConflictState)>;

pub fn take_snapshot(
    input: &SnapshotInput,
    cache: &SnapshotCache,
) -> Result<RepoSnapshot, GitError> {
    let dir = input.dir;
    let raw = list_branches(dir)?;
    let names: Vec<String> = raw.iter().map(|b| b.name.clone()).collect();
    let heads: HashMap<String, String> = raw
        .iter()
        .map(|b| (b.name.clone(), b.head.clone()))
        .collect();
    let current = raw.iter().find(|b| b.is_current).map(|b| b.name.as_str());
    let default = default_branch(dir, &names, current);
    let targets: Vec<String> = input
        .plans
        .iter()
        .filter_map(|p| p.target_branch.clone())
        .collect();
    let cands = candidates(&names, &default, &targets);
    let integration: Vec<String> = [default.clone(), "develop".into()]
        .into_iter()
        .chain(targets.iter().cloned())
        .filter(|b| names.contains(b))
        .collect();
    let sig: String = cands
        .iter()
        .map(|c| format!("{c}={};", heads.get(c).map_or("", String::as_str)))
        .collect();
    let mut warnings = Vec::new();
    let worktrees = list_worktrees(dir).unwrap_or_else(|e| {
        warnings.push(e.to_string());
        Vec::new()
    });
    let dirty = run_git(dir, &["status", "--porcelain"]).is_ok_and(|s| !s.is_empty());

    let mut lock = cache.0.lock().unwrap_or_else(|e| e.into_inner());
    let old = lock
        .remove(&dir.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut kept = HashMap::new();
    let mut branches = Vec::new();
    for b in raw {
        let reg = input
            .records
            .iter()
            .find(|r| r.branch == b.name)
            .map(|r| r.base.clone());
        let reg_head = reg
            .as_ref()
            .and_then(|r| heads.get(r))
            .map_or("", String::as_str);
        let key = format!("{}|{}|{reg:?}={reg_head}|{sig}", b.name, b.head);
        let (base, conflict) = old.get(&key).cloned().unwrap_or_else(|| {
            let base = detect_base(dir, &b.name, reg.as_deref(), &cands, &integration);
            let conflict = match &base.base {
                Some(target) if base.ahead > 0 => merge_conflicts(dir, target, &b.name),
                _ => ConflictState::Clean,
            };
            (base, conflict)
        });
        kept.insert(key, (base.clone(), conflict.clone()));
        let task = task_link(&b.name, input.records, input.plans);
        let base_head = base.base.as_ref().and_then(|x| heads.get(x));
        // At the base's own commit it is merged only when the plan says so (a fresh branch is not).
        let merged = base.base.is_some()
            && base.ahead == 0
            && (base_head != Some(&b.head) || task.as_ref().is_some_and(|t| t.done));
        let worktree_path = worktrees
            .iter()
            .find(|w| !w.is_main && w.branch.as_deref() == Some(b.name.as_str()))
            .map(|w| w.path.clone());
        let uncommitted = worktree_path
            .as_deref()
            .map_or(0, |p| uncommitted(Path::new(p)));
        branches.push(BranchInfo {
            name: b.name,
            head: b.head,
            is_current: b.is_current,
            upstream: b.upstream,
            ahead_upstream: b.ahead_upstream,
            behind_upstream: b.behind_upstream,
            upstream_gone: b.upstream_gone,
            base: base.base,
            base_source: base.source,
            ahead_base: base.ahead,
            behind_base: base.behind,
            merged_into_base: merged,
            worktree_path,
            uncommitted,
            last_commit: b.last_commit,
            task,
            conflict,
            conflicts_with: Vec::new(),
        });
    }
    let repo_key = dir.to_string_lossy().to_string();
    lock.insert(repo_key.clone(), kept);
    drop(lock);
    let mut pairs = cache.1.lock().unwrap_or_else(|e| e.into_inner());
    let old_pairs = pairs.remove(&repo_key).unwrap_or_default();
    pairs.insert(
        repo_key,
        add_sibling_conflicts(dir, &mut branches, &old_pairs),
    );
    Ok(RepoSnapshot {
        repo: input.repo.to_string(),
        default_branch: default,
        branches,
        worktrees,
        dirty,
        warnings,
        taken_at_ms: input.now_ms,
    })
}
