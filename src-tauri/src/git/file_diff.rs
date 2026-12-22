//! What a branch changes in one file, as Git's own diff text.

use std::path::Path;

use serde::Serialize;

use super::run::{run_git_status, GitError};

pub const MAX_LINES: usize = 2000;
pub const MAX_BYTES: usize = 200 * 1024;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FileDiff {
    pub text: String,
    pub truncated: bool,
}

/// At most `MAX_LINES` lines and `MAX_BYTES` bytes, never in the middle of a character.
fn clip(mut text: String) -> FileDiff {
    let lines = text.match_indices('\n').nth(MAX_LINES - 1);
    let mut end = lines.map_or(text.len(), |(i, _)| i + 1).min(MAX_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let truncated = end < text.len();
    text.truncate(end);
    FileDiff { text, truncated }
}

/// Changes of `path` (from the repository's root) since `branch` left `base`.
pub fn file_diff(repo: &Path, base: &str, branch: &str, path: &str) -> Result<FileDiff, GitError> {
    let range = format!("{base}...{branch}");
    if path.is_empty() {
        // An empty pathspec would mean every file.
        return Err(GitError::Failed {
            args: format!("diff {range}"),
            stderr: "no file given".into(),
        });
    }
    // Literal: a file may be called `a[1]*.txt` or `:x`.
    let spec = format!(":(top,literal){path}");
    let args = [
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        &range,
        "--",
        &spec,
    ];
    let (code, out, err) = run_git_status(repo, &args)?;
    if code != 0 {
        return Err(GitError::Failed {
            args: args.join(" "),
            stderr: err.trim().into(),
        });
    }
    Ok(clip(out))
}

#[cfg(test)]
mod tests {
    use super::super::fetch::fetch;
    use super::super::remote::tests::{commit, git, push_branch, team};
    use super::*;

    #[test]
    fn clips_lines_and_bytes() {
        let exact = "x\n".repeat(MAX_LINES);
        assert!(!clip(exact.clone()).truncated);
        let long = clip(exact.clone() + "more");
        assert_eq!((long.text, long.truncated), (exact, true));
        // "ł" has two bytes and the limit falls inside one.
        let wide = clip(format!("a{}", "ł".repeat(MAX_BYTES)));
        assert_eq!((wide.text.len(), wide.truncated), (MAX_BYTES - 1, true));
    }

    #[test]
    fn diff_of_one_file_without_checkout() {
        let (_tmp, mine, mate) = team();
        push_branch(&mate, "x", "zażółć [1].txt", "ala\n");
        commit(&mate, "zażółć 1.txt", "inny\n");
        commit(&mate, "long.txt", &"line\n".repeat(MAX_LINES + 5));
        commit(&mate, "img.bin", "a\0b");
        git(&mate, &["push", "-q", "origin", "x"]);
        fetch(&mine).unwrap();
        let (base, branch) = ("refs/remotes/origin/main", "refs/remotes/origin/x");
        let diff = |path| file_diff(&mine, base, branch, path);
        let d = diff("zażółć [1].txt").unwrap();
        assert!(d.text.ends_with("+ala\n") && !d.text.contains("inny") && !d.truncated);
        let long = diff("long.txt").unwrap();
        assert!(long.truncated);
        assert_eq!(long.text.lines().count(), MAX_LINES);
        assert!(diff("img.bin").unwrap().text.contains("Binary files"));
        assert_eq!(diff("--stat").unwrap().text, "");
        assert!(diff("").is_err());
    }
}
