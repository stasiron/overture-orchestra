//! Git module tests on real temporary repositories.

#[path = "git_repo/support.rs"]
mod support;

#[path = "git_repo/base.rs"]
mod base;
#[path = "git_repo/cleanup.rs"]
mod cleanup;
#[path = "git_repo/commits.rs"]
mod commits;
#[path = "git_repo/conflicts.rs"]
mod conflicts;
#[path = "git_repo/fix.rs"]
mod fix;
#[path = "git_repo/graph.rs"]
mod graph;
#[path = "git_repo/merged.rs"]
mod merged;
#[path = "git_repo/siblings.rs"]
mod siblings;
#[path = "git_repo/snapshot.rs"]
mod snapshot;
