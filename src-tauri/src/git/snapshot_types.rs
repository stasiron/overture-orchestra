//! What `take_snapshot` reads and returns.

use std::path::Path;

use serde::Serialize;

use super::base::BaseSource;
use super::conflicts::ConflictState;
use super::conventional::CommitInfo;
use super::link::TaskLink;
use super::siblings::SiblingConflict;
use super::worktrees::WorktreeInfo;
use crate::plan::Plan;
use crate::worktree::registry::WorktreeRecord;

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BranchInfo {
    pub name: String,
    pub head: String,
    pub is_current: bool,
    pub upstream: Option<String>,
    pub ahead_upstream: u32,
    pub behind_upstream: u32,
    pub upstream_gone: bool,
    pub base: Option<String>,
    pub base_source: BaseSource,
    pub ahead_base: u32,
    pub behind_base: u32,
    pub merged_into_base: bool,
    /// A linked worktree (not the repository folder itself) that has the branch checked out.
    pub worktree_path: Option<String>,
    /// Uncommitted files in that worktree: the agent's work in progress.
    pub uncommitted: u32,
    pub last_commit: CommitInfo,
    pub task: Option<TaskLink>,
    pub conflict: ConflictState,
    /// Branches with the same base that would conflict with this one once either is merged.
    pub conflicts_with: Vec<SiblingConflict>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RepoSnapshot {
    /// "" = the project folder, else the submodule path.
    pub repo: String,
    pub default_branch: String,
    pub branches: Vec<BranchInfo>,
    pub worktrees: Vec<WorktreeInfo>,
    /// Uncommitted changes in the repository folder.
    pub dirty: bool,
    pub warnings: Vec<String>,
    pub taken_at_ms: u64,
}

pub struct SnapshotInput<'a> {
    pub dir: &'a Path,
    pub repo: &'a str,
    /// Worktree records of this repository.
    pub records: &'a [WorktreeRecord],
    /// Plans of this repository.
    pub plans: &'a [Plan],
    pub now_ms: u64,
}
