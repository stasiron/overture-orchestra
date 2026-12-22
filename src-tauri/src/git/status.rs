//! The state of the working folder: branch, changed files, merge and stashes.

use std::path::Path;

use serde::Serialize;

use super::run::{run_git, run_git_status, GitError};

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChangedFile {
    /// From the repository's root; a new folder ends with "/".
    pub path: String,
    pub old_path: Option<String>,
    /// Git's status letter (M, A, D, R…) of what is added to the next commit.
    pub staged: Option<char>,
    /// The letter of what is changed but not added.
    pub unstaged: Option<char>,
    pub untracked: bool,
    pub conflicted: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkStatus {
    /// None = detached HEAD.
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<ChangedFile>,
    pub merging: bool,
    pub stashes: u32,
    pub head_is_merge: bool,
    pub head_has_parent: bool,
    pub remotes: Vec<String>,
}

fn header(status: &mut WorkStatus, line: &str) {
    if let Some(name) = line.strip_prefix("branch.head ") {
        status.branch = (name != "(detached)").then(|| name.to_string());
    } else if let Some(name) = line.strip_prefix("branch.upstream ") {
        status.upstream = Some(name.to_string());
    } else if let Some(counts) = line.strip_prefix("branch.ab ") {
        for part in counts.split(' ') {
            if let Some(n) = part.strip_prefix('+') {
                status.ahead = n.parse().unwrap_or(0);
            } else if let Some(n) = part.strip_prefix('-') {
                status.behind = n.parse().unwrap_or(0);
            }
        }
    }
}

/// A changed entry: `fields` space-separated values, the second is `XY`, the last is the path.
fn entry(record: &str, fields: usize) -> Option<ChangedFile> {
    let parts: Vec<&str> = record.splitn(fields, ' ').collect();
    if parts.len() != fields {
        return None;
    }
    let mut letters = parts[1].chars().map(|c| (c != '.').then_some(c));
    Some(ChangedFile {
        path: parts[fields - 1].to_string(),
        staged: letters.next().flatten(),
        unstaged: letters.next().flatten(),
        ..ChangedFile::default()
    })
}

/// Reads `git status --porcelain=v2 --branch -z`; fills only what that output holds.
pub fn parse_status(out: &str) -> WorkStatus {
    let mut status = WorkStatus::default();
    let mut records = out.split('\0');
    while let Some(record) = records.next() {
        let file = match record.split_once(' ') {
            Some(("#", line)) => {
                header(&mut status, line);
                None
            }
            Some(("1", _)) => entry(record, 9),
            // A rename or copy: the old path is the next NUL-terminated record.
            Some(("2", _)) => {
                let old = records.next().map(str::to_string);
                entry(record, 10).map(|f| ChangedFile { old_path: old, ..f })
            }
            // A conflict is neither added nor just changed.
            Some(("u", _)) => entry(record, 11).map(|f| ChangedFile {
                staged: None,
                unstaged: None,
                conflicted: true,
                ..f
            }),
            Some(("?", path)) => Some(ChangedFile {
                path: path.to_string(),
                untracked: true,
                ..ChangedFile::default()
            }),
            _ => None,
        };
        status.files.extend(file);
    }
    status
}

pub fn work_status(repo: &Path) -> Result<WorkStatus, GitError> {
    // No optional locks: reading must not collide with a command running in the terminal.
    let args = [
        "--no-optional-locks",
        "status",
        "--porcelain=v2",
        "--branch",
        "-z",
    ];
    let (code, out, err) = run_git_status(repo, &args)?;
    if code != 0 {
        return Err(GitError::Failed {
            args: args.join(" "),
            stderr: err.trim().into(),
        });
    }
    let mut status = parse_status(&out);
    let (merge, _, _) = run_git_status(repo, &["rev-parse", "-q", "--verify", "MERGE_HEAD"])?;
    status.merging = merge == 0;
    let stashes = run_git(repo, &["stash", "list", "--format=%H"])?;
    status.stashes = stashes.lines().count() as u32;
    // "<head> <parent>…"; fails in a repository without commits.
    let (code, line, _) = run_git_status(repo, &["rev-list", "--parents", "-n", "1", "HEAD"])?;
    let parents = match code {
        0 => line.split_whitespace().count().saturating_sub(1),
        _ => 0,
    };
    status.head_has_parent = parents > 0;
    status.head_is_merge = parents > 1;
    let remotes = run_git(repo, &["remote"])?;
    status.remotes = remotes.lines().map(str::to_string).collect();
    Ok(status)
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
