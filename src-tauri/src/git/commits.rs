//! What a branch adds on top of its base: commits, changed files, ahead/behind, merged.

use std::path::Path;

use serde::Serialize;

use super::conventional::{parse_conventional, CommitInfo};
use super::run::{run_git, run_git_status, GitError};

pub const MAX_COMMITS: u32 = 100;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FileStat {
    pub path: String,
    pub insertions: u32,
    pub deletions: u32,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiffStat {
    pub files: Vec<FileStat>,
    pub insertions: u32,
    pub deletions: u32,
}

pub fn parse_log(out: &str) -> Vec<CommitInfo> {
    out.lines()
        .filter_map(|line| {
            let [hash, short, author, time, subject] = line.split('\0').collect::<Vec<_>>()[..]
            else {
                return None;
            };
            let (kind, scope, breaking) = parse_conventional(subject);
            Some(CommitInfo {
                hash: hash.into(),
                short: short.into(),
                subject: subject.into(),
                author: author.into(),
                time_ms: time.parse::<u64>().unwrap_or(0) * 1000,
                kind,
                scope,
                breaking,
            })
        })
        .collect()
}

/// `git diff --numstat` lines; binary files ("-") count as 0.
pub fn parse_numstat(out: &str) -> DiffStat {
    let mut stat = DiffStat::default();
    for line in out.lines() {
        let mut f = line.splitn(3, '\t');
        let (Some(ins), Some(del), Some(path)) = (f.next(), f.next(), f.next()) else {
            continue;
        };
        let file = FileStat {
            path: path.to_string(),
            insertions: ins.parse().unwrap_or(0),
            deletions: del.parse().unwrap_or(0),
        };
        stat.insertions += file.insertions;
        stat.deletions += file.deletions;
        stat.files.push(file);
    }
    stat
}

/// Newest first, at most `MAX_COMMITS`; without a base, the branch's own history.
pub fn branch_commits(
    repo: &Path,
    base: Option<&str>,
    branch: &str,
) -> Result<Vec<CommitInfo>, GitError> {
    let range = base.map_or(branch.to_string(), |b| format!("{b}..{branch}"));
    let n = format!("-n{MAX_COMMITS}");
    let out = run_git(
        repo,
        &[
            "log",
            "--format=%H%x00%h%x00%an%x00%ct%x00%s",
            &n,
            &range,
            "--",
        ],
    )?;
    Ok(parse_log(&out))
}

/// Files the branch changes since it left the base (`base...branch`).
pub fn diff_stat(repo: &Path, base: &str, branch: &str) -> Result<DiffStat, GitError> {
    let out = run_git(
        repo,
        &["diff", "--numstat", &format!("{base}...{branch}"), "--"],
    )?;
    Ok(parse_numstat(&out))
}

/// (ahead, behind): commits only on the branch, commits only on the base.
pub fn ahead_behind(repo: &Path, base: &str, branch: &str) -> Result<(u32, u32), GitError> {
    let out = run_git(
        repo,
        &[
            "rev-list",
            "--left-right",
            "--count",
            &format!("{base}...{branch}"),
        ],
    )?;
    let mut n = out
        .split_whitespace()
        .map(|x| x.parse::<u32>().unwrap_or(0));
    let behind = n.next().unwrap_or(0);
    Ok((n.next().unwrap_or(0), behind))
}

/// Every commit of `branch` is in `base`.
pub fn is_merged(repo: &Path, branch: &str, base: &str) -> bool {
    matches!(
        run_git_status(repo, &["merge-base", "--is-ancestor", branch, base]),
        Ok((0, _, _))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numstat_and_log_lines() {
        let s = parse_numstat("3\t1\tsrc/a.rs\n-\t-\timg.png\n10\t0\tdocs/{old => new}.md\n");
        assert_eq!((s.insertions, s.deletions, s.files.len()), (13, 1, 3));
        assert_eq!(s.files[1].path, "img.png");
        let l = parse_log("abc\0ab\0Ann\x001700000000\0fix(ui): x\nbad\n");
        assert_eq!(l.len(), 1);
        assert_eq!(
            (l[0].kind.as_deref(), l[0].time_ms),
            (Some("fix"), 1_700_000_000_000)
        );
    }
}
