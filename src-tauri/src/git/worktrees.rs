//! `git worktree list --porcelain`.

use std::path::Path;

use serde::Serialize;

use super::run::{run_git, GitError};

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeInfo {
    /// Forward slashes, as git prints it.
    pub path: String,
    /// Short branch name; None for a detached HEAD.
    pub branch: Option<String>,
    pub head: String,
    /// The repository's own folder (the first entry).
    pub is_main: bool,
}

pub fn parse_worktrees(out: &str) -> Vec<WorktreeInfo> {
    let mut list: Vec<WorktreeInfo> = Vec::new();
    for line in out.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            list.push(WorktreeInfo {
                path: path.to_string(),
                is_main: list.is_empty(),
                ..Default::default()
            });
        } else if let Some(w) = list.last_mut() {
            if let Some(h) = line.strip_prefix("HEAD ") {
                w.head = h.to_string();
            } else if let Some(b) = line.strip_prefix("branch ") {
                w.branch = Some(b.strip_prefix("refs/heads/").unwrap_or(b).to_string());
            }
        }
    }
    list
}

/// Changed or new files in `git status --porcelain` output.
pub fn count_changes(porcelain: &str) -> u32 {
    porcelain.lines().filter(|l| !l.trim().is_empty()).count() as u32
}

/// Uncommitted files in a worktree folder (0 when git cannot tell).
pub fn uncommitted(path: &Path) -> u32 {
    run_git(path, &["status", "--porcelain"]).map_or(0, |s| count_changes(&s))
}

pub fn list_worktrees(repo: &Path) -> Result<Vec<WorktreeInfo>, GitError> {
    let out = run_git(repo, &["worktree", "list", "--porcelain"])?;
    Ok(parse_worktrees(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_detached_and_locked_worktrees() {
        let out = "worktree C:/repo\nHEAD aaa\nbranch refs/heads/main\n\n\
                   worktree C:/wt/x\nHEAD bbb\ndetached\n\n\
                   worktree C:/wt/y\nHEAD ccc\nbranch refs/heads/2o/a/step-1\nlocked\nprunable gitdir file points to non-existent location\n";
        let w = parse_worktrees(out);
        assert_eq!(w.len(), 3);
        assert!(w[0].is_main && !w[1].is_main);
        assert_eq!(w[0].branch.as_deref(), Some("main"));
        assert_eq!((w[1].branch.as_deref(), w[1].head.as_str()), (None, "bbb"));
        assert_eq!(w[2].branch.as_deref(), Some("2o/a/step-1"));
        assert_eq!(w[2].path, "C:/wt/y");
    }

    #[test]
    fn counts_changed_files() {
        assert_eq!(count_changes(""), 0);
        assert_eq!(count_changes(" M src/a.js\n?? new.txt\n"), 2);
    }
}
