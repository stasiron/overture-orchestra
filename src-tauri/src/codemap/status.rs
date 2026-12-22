//! Whether a project has a graph, how old it is and how far the code moved since.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::MapStatus;
use crate::git::run_git;

/// The viewer's own order: the legacy folder wins.
const DIRS: [&str; 2] = [".understand-anything", ".ua"];
const GRAPH: &str = "knowledge-graph.json";

/// Only these fields are kept; serde skips the (large) rest of the graph.
#[derive(Deserialize, Default)]
struct Graph {
    #[serde(default)]
    project: Meta,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Meta {
    analyzed_at: Option<String>,
    git_commit_hash: Option<String>,
}

pub(super) fn graph_file(project: &Path) -> Option<PathBuf> {
    DIRS.iter()
        .map(|d| project.join(d).join(GRAPH))
        .find(|f| f.is_file())
}

/// A broken graph still "exists": the viewer says what is wrong with it.
pub fn map_status(project: &Path) -> MapStatus {
    let Some(file) = graph_file(project) else {
        return MapStatus::default();
    };
    let meta = std::fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str::<Graph>(&text).ok())
        .unwrap_or_default()
        .project;
    MapStatus {
        exists: true,
        analyzed_at: meta.analyzed_at,
        commits_behind: meta
            .git_commit_hash
            .as_deref()
            .and_then(|c| commits_behind(project, c)),
        commit: meta.git_commit_hash,
    }
}

/// The hash comes from a file in the repository, so only hex reaches git.
fn commits_behind(project: &Path, commit: &str) -> Option<u32> {
    if commit.len() < 4 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let range = format!("{commit}..HEAD");
    run_git(project, &["rev-list", "--count", &range])
        .ok()?
        .parse()
        .ok()
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
