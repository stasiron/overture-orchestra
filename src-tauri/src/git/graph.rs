//! Commits of all local branches (and the server's, when asked) with their parents, for the Git tab's graph.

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
    /// Server branches pointing at this commit (`origin/x`); empty unless asked for.
    pub remote_refs: Vec<String>,
    pub subject: String,
    pub author: String,
    pub time_ms: u64,
    pub kind: Option<String>,
}

/// Short names of the `%D` refs under `prefix`: ("HEAD -> refs/heads/main, refs/remotes/origin/a",
/// "refs/heads/") → ["main"]. Full names, because a local branch may be called `origin/a`.
fn refs_under(d: &str, prefix: &str) -> Vec<String> {
    d.split(", ")
        .filter_map(|r| r.trim_start_matches("HEAD -> ").strip_prefix(prefix))
        .map(String::from)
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
                refs: refs_under(refs, "refs/heads/"),
                remote_refs: refs_under(refs, "refs/remotes/"),
                author: author.into(),
                time_ms: time.parse::<u64>().unwrap_or(0) * 1000,
                kind: parse_conventional(subject).0,
                subject: subject.into(),
            })
        })
        .collect()
}

/// Newest first in topological order (children before parents), at most `GRAPH_LIMIT` commits.
pub fn graph_log(repo: &Path, include_remote: bool) -> Result<Vec<GraphCommit>, GitError> {
    let n = format!("-n{GRAPH_LIMIT}");
    let mut args = vec![
        "log",
        "--branches",
        "--topo-order",
        &n,
        "--decorate=full",
        "--decorate-refs=refs/heads",
        "--format=%H%x00%P%x00%D%x00%an%x00%ct%x00%s",
    ];
    if include_remote {
        args.extend([
            "--remotes",
            "--decorate-refs=refs/remotes",
            "--decorate-refs-exclude=refs/remotes/*/HEAD",
        ]);
    }
    Ok(parse_graph(&run_git(repo, &args)?))
}

#[cfg(test)]
mod tests {
    use super::super::fetch::fetch;
    use super::super::remote::tests::{git, push_branch, team};
    use super::*;

    #[test]
    fn parses_parents_and_refs() {
        let out = "c\0b a\0HEAD -> refs/heads/main, refs/heads/origin/x, refs/remotes/origin/x\0Ann\x001700000000\0Merge feat/a\nb\0\0\0Bob\x001\0feat: start\nbad\n";
        let g = parse_graph(out);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].parents, ["b", "a"]);
        assert_eq!(g[0].refs, ["main", "origin/x"]);
        assert_eq!(g[0].remote_refs, ["origin/x"]);
        assert!(g[1].parents.is_empty() && g[1].refs.is_empty());
        assert_eq!(g[1].kind.as_deref(), Some("feat"));
    }

    #[test]
    fn graph_tells_server_branches_from_local_ones() {
        let (_tmp, mine, mate) = team();
        push_branch(&mate, "x", "x.txt", "x\n");
        fetch(&mine).unwrap();
        git(&mine, &["remote", "set-head", "origin", "main"]);
        git(&mine, &["branch", "-q", "origin/x", "main"]);
        let all = graph_log(&mine, true).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(
            (all[0].refs.len(), &all[0].remote_refs[..]),
            (0, &["origin/x".to_string()][..])
        );
        assert_eq!(all[1].remote_refs, ["origin/main"]);
        let local = graph_log(&mine, false).unwrap();
        assert_eq!(local.len(), 1);
        assert!(local[0].remote_refs.is_empty());
        assert_eq!(local[0].refs, all[1].refs);
        assert!(local[0].refs.contains(&"origin/x".to_string()));
    }
}
