//! Git through the `git` command line only (no libgit2).

pub mod run;

pub use run::{run_git, GitError};
