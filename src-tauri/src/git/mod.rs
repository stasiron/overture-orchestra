//! Git through the `git` command line only (no libgit2).

pub mod base;
pub mod branches;
pub mod commits;
pub mod conflicts;
pub mod conventional;
pub mod github;
pub mod run;
pub mod worktrees;

pub use branches::{list_branches, RawBranch};
pub use conventional::{parse_conventional, CommitInfo};
pub use run::{run_git, run_git_status, GitError};
pub use worktrees::{list_worktrees, WorktreeInfo};
