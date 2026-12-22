//! Git through the `git` command line only (no libgit2).

pub mod base;
pub mod branches;
pub mod candidates;
pub mod cleanup;
pub mod clone_target;
pub mod commit_changes;
pub mod commits;
pub mod conflicts;
pub mod conventional;
pub mod fetch;
pub mod file_diff;
pub mod fix;
pub mod github;
pub mod github_status;
pub mod graph;
pub mod link;
pub mod merged;
pub mod project;
pub mod remote;
pub mod run;
pub mod siblings;
pub mod snapshot;
pub mod snapshot_types;
pub mod status;
pub mod worktrees;

pub use branches::{list_branches, RawBranch};
pub use conventional::{parse_conventional, CommitInfo};
pub use run::{run_git, run_git_status, GitError};
pub use worktrees::{list_worktrees, WorktreeInfo};
