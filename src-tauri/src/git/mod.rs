//! Git through the `git` command line only (no libgit2).

pub mod conventional;
pub mod run;

pub use conventional::{parse_conventional, CommitInfo};
pub use run::{run_git, run_git_status, GitError};
