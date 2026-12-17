//! Would merging a branch into its base conflict? `git merge-tree` answers without touching any working tree.

use std::path::Path;

use serde::Serialize;

use super::run::run_git_status;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum ConflictState {
    Clean,
    Conflicts {
        files: Vec<String>,
    },
    /// git could not tell (old git, missing branch…).
    #[default]
    Unknown,
}

/// Exit 0 → clean; exit 1 with output → conflicts: the tree id, then one conflicted file per line until a blank line.
pub fn parse_merge_tree(code: i32, stdout: &str) -> ConflictState {
    match code {
        0 => ConflictState::Clean,
        // A bad revision also exits 1, but prints no tree id.
        1 if !stdout.trim().is_empty() => {
            let mut files: Vec<String> = Vec::new();
            for line in stdout.lines().skip(1).take_while(|l| !l.trim().is_empty()) {
                if !files.iter().any(|f| f == line) {
                    files.push(line.to_string());
                }
            }
            ConflictState::Conflicts { files }
        }
        _ => ConflictState::Unknown,
    }
}

pub fn merge_conflicts(repo: &Path, base: &str, branch: &str) -> ConflictState {
    let args = [
        "merge-tree",
        "--write-tree",
        "--name-only",
        "--no-messages",
        base,
        branch,
    ];
    match run_git_status(repo, &args) {
        Ok((code, out, _)) => parse_merge_tree(code, &out),
        Err(_) => ConflictState::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_and_file_list() {
        assert_eq!(parse_merge_tree(0, "abc\n"), ConflictState::Clean);
        assert_eq!(
            parse_merge_tree(1, "abc\nsrc/a.rs\nsrc/a.rs\nb.txt\n\nAuto-merging x\n"),
            ConflictState::Conflicts {
                files: vec!["src/a.rs".into(), "b.txt".into()]
            }
        );
        assert_eq!(parse_merge_tree(128, ""), ConflictState::Unknown);
        assert_eq!(parse_merge_tree(1, ""), ConflictState::Unknown);
    }
}
