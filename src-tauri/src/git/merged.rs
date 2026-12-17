//! How a merged branch went into its base: the commit on the base's own line that brought it in,
//! and the branch's commits that came with it.

use std::path::Path;

use serde::Serialize;

use super::commits::{parse_log, MAX_COMMITS};
use super::conventional::CommitInfo;
use super::run::{run_git, GitError};

const FORMAT: &str = "--format=%H%x00%h%x00%an%x00%ct%x00%s";

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct MergedInfo {
    /// The first commit on the base's first-parent line that contains the branch.
    pub via: Option<CommitInfo>,
    /// The base moved onto the branch without a merge commit, or the branch sits on the base's line.
    pub fast_forward: bool,
    /// The branch's commits the merge brought in (newest first).
    pub commits: Vec<CommitInfo>,
}

pub fn merged_info(repo: &Path, base: &str, branch: &str) -> Result<MergedInfo, GitError> {
    let line = run_git(
        repo,
        &[
            "rev-list",
            "--first-parent",
            "--ancestry-path",
            "--reverse",
            &format!("{branch}..{base}"),
        ],
    )?;
    let Some(via) = line.lines().next() else {
        return Ok(MergedInfo::default());
    };
    let head = run_git(repo, &["rev-parse", &format!("{branch}^{{commit}}")])?;
    let parents = run_git(repo, &["rev-list", "--parents", "-n1", via])?;
    let parents: Vec<&str> = parents.split_whitespace().skip(1).collect();
    let via_info = parse_log(&run_git(repo, &["log", "-n1", FORMAT, via])?).pop();
    // A merge whose first parent is not the branch itself brought the branch's commits in.
    if parents.len() < 2 || parents[0] == head {
        return Ok(MergedInfo {
            via: via_info,
            fast_forward: true,
            commits: Vec::new(),
        });
    }
    let n = format!("-n{MAX_COMMITS}");
    let range = format!("{}..{head}", parents[0]);
    let commits = parse_log(&run_git(repo, &["log", FORMAT, &n, &range, "--"])?);
    Ok(MergedInfo {
        via: via_info,
        fast_forward: false,
        commits,
    })
}
