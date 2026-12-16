//! One git worktree per plan step, on branch `2o/<slug>/step-<n>`.

pub mod create;
pub mod registry;

pub use create::{branch_name, ensure_worktree, worktree_path, WorktreeError};
pub use registry::{WorktreeRecord, WorktreeRegistry};
