//! Commits of all local branches with their parents, for the Git tab's graph.

use std::path::Path;

use serde::Serialize;

use super::conventional::parse_conventional;
use super::run::{run_git, GitError};

pub const GRAPH_LIMIT: u32 = 300;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct GraphCommit {
    pub hash: String,
    pub short: String,
    /// First parent first (the branch it was made on), then merged parents.
    pub parents: Vec<String>,
    /// Local branches pointing at this commit.
    pub refs: Vec<String>,
    pub subject: String,
    pub author: String,
    pub time_ms: u64,
    pub kind: Option<String>,
}

/// "HEAD -> main, feat/a" → ["main", "feat/a"].
fn parse_refs(d: &str) -> Vec<String> {
    d.split(", ")
        .map(|r| r.trim().trim_start_matches("HEAD -> ").to_string())
        .filter(|r| !r.is_empty() && r != "HEAD")
        .collect()
}

pub fn parse_graph(out: &str) -> Vec<GraphCommit> {
    out.lines()
        .filter_map(|line| {
            let [hash, parents, refs, author, time, subject] =
                line.split('\0').collect::<Vec<_>>()[..]
            else {
                return None;
            };
            Some(GraphCommit {
                short: hash.chars().take(7).collect(),
                hash: hash.into(),
                parents: parents.split_whitespace().map(String::from).collect(),
                refs: parse_refs(refs),
                author: author.into(),
                time_ms: time.parse::<u64>().unwrap_or(0) * 1000,
                kind: parse_conventional(subject).0,
                subject: subject.into(),
            })
        })
        .collect()
}

/// Newest first in topological order (children before parents), at most `GRAPH_LIMIT` commits.
pub fn graph_log(repo: &Path) -> Result<Vec<GraphCommit>, GitError> {
    let n = format!("-n{GRAPH_LIMIT}");
    let out = run_git(
        repo,
        &[
            "log",
            "--branches",
            "--topo-order",
            &n,
            "--decorate-refs=refs/heads",
            "--format=%H%x00%P%x00%D%x00%an%x00%ct%x00%s",
        ],
    )?;
    Ok(parse_graph(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_parents_and_refs() {
        let out = "c\0b a\0HEAD -> main, feat/x\0Ann\x001700000000\0Merge feat/a\nb\0\0\0Bob\x001\0feat: start\nbad\n";
        let g = parse_graph(out);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].parents, ["b", "a"]);
        assert_eq!(g[0].refs, ["main", "feat/x"]);
        assert!(g[1].parents.is_empty() && g[1].refs.is_empty());
        assert_eq!(g[1].kind.as_deref(), Some("feat"));
    }
}
