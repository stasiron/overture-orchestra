//! What one commit changes against its first parent; for a merge that is all the work it brought in.

use std::path::Path;

use super::commits::{branch_commits, parse_numstat, DiffStat};
use super::run::{run_git, GitError};

/// Characters kept of one file's diff. The whole diff is not cut at one place, because one big file
/// would then hide all the files after it.
pub const MAX_FILE_CHARS: usize = 6000;

/// The same text whatever the user's git settings are.
const DIFF: &str = "-c core.quotePath=false diff --no-ext-diff --no-textconv --no-color \
                    --submodule=short --src-prefix=a/ --dst-prefix=b/";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CommitChanges {
    pub subject: String,
    pub body: String,
    pub is_merge: bool,
    /// Subjects a merge brought in, oldest first, without the merge itself; empty for other commits.
    pub commits: Vec<String>,
    pub files: DiffStat,
    /// Git's diff text, one item per file, each at most `MAX_FILE_CHARS` characters.
    pub diffs: Vec<String>,
}

/// Hashes come from the UI; only a full one (SHA-1 or SHA-256) may reach git.
pub fn check_hash(hash: &str) -> Result<&str, GitError> {
    if matches!(hash.len(), 40 | 64) && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Ok(hash);
    }
    Err(GitError::Failed {
        args: "show".into(),
        stderr: format!("not a full commit hash: {hash}"),
    })
}

/// "diff --git" can only start a line in a file's header: lines of content start with "+", "-" or " ".
fn split_files(diff: &str) -> Vec<String> {
    let starts = std::iter::once(0).chain(diff.match_indices("\ndiff --git ").map(|(i, _)| i + 1));
    let ends = starts.clone().skip(1).chain([diff.len()]);
    starts
        .zip(ends)
        .map(|(start, end)| diff[start..end].chars().take(MAX_FILE_CHARS).collect())
        .filter(|file: &String| !file.is_empty())
        .collect()
}

pub fn commit_changes(repo: &Path, hash: &str) -> Result<CommitChanges, GitError> {
    check_hash(hash)?;
    let format = "--format=%H%x00%P%x00%s%x00%b";
    let out = run_git(repo, &["log", "-n1", format, hash, "--"])?;
    let mut fields = out.splitn(4, '\0').map(str::trim);
    let mut next = || fields.next().unwrap_or_default().to_string();
    let (hash, parents, subject, body) = (next(), next(), next(), next());
    let is_merge = parents.contains(' ');
    let base = match parents.split(' ').next() {
        Some(parent) if !parent.is_empty() => parent.to_string(),
        // The repository's first commit is compared with the empty tree (no input = no files).
        _ => run_git(repo, &["hash-object", "-t", "tree", "--stdin"])?,
    };
    let mut commits = Vec::new();
    if is_merge {
        let brought = branch_commits(repo, Some(&base), &hash)?;
        commits.extend(brought.into_iter().filter(|c| c.hash != hash));
        commits.reverse();
    }
    let diff = |option: &str| {
        let mut args: Vec<&str> = DIFF.split(' ').collect();
        args.extend([option, &base, &hash, "--"]);
        run_git(repo, &args)
    };
    Ok(CommitChanges {
        subject,
        body,
        is_merge,
        commits: commits.into_iter().map(|c| c.subject).collect(),
        files: parse_numstat(&diff("--numstat")?),
        diffs: split_files(&diff("--patch")?),
    })
}

#[cfg(test)]
mod tests {
    use super::super::remote::tests::{commit, git, team};
    use super::*;

    fn head(repo: &Path) -> String {
        git(repo, &["rev-parse", "HEAD"])
    }

    fn paths(c: &CommitChanges) -> Vec<&str> {
        c.files.files.iter().map(|f| f.path.as_str()).collect()
    }

    #[test]
    fn plain_and_first_commit() {
        let (_tmp, repo, _) = team();
        let first = commit_changes(&repo, &head(&repo)).unwrap();
        assert_eq!((paths(&first), first.is_merge), (vec!["readme.md"], false));
        assert!(first.diffs[0].ends_with("+hi"), "{:?}", first.diffs);

        std::fs::write(repo.join("big.txt"), "ł\n".repeat(MAX_FILE_CHARS)).unwrap();
        std::fs::write(repo.join("żółw.txt"), "diff --git a/x b/x\n").unwrap();
        git(&repo, &["add", "."]);
        git(
            &repo,
            &["commit", "-q", "-m", "feat: two", "-m", "Why.\n\nMore."],
        );
        let c = commit_changes(&repo, &head(&repo)).unwrap();
        assert_eq!(
            (c.subject.as_str(), c.body.as_str()),
            ("feat: two", "Why.\n\nMore.")
        );
        assert_eq!(paths(&c), ["big.txt", "żółw.txt"]);
        assert_eq!((c.diffs.len(), c.commits.len()), (2, 0));
        assert_eq!(c.diffs[0].chars().count(), MAX_FILE_CHARS);
        assert!(c.diffs[1].contains("b/żółw.txt") && c.diffs[1].ends_with("+diff --git a/x b/x"));
    }

    #[test]
    fn merge_is_all_the_work_it_brought_in() {
        let (_tmp, repo, _) = team();
        git(&repo, &["switch", "-q", "-c", "x"]);
        commit(&repo, "a.txt", "a\n");
        commit(&repo, "b.txt", "b\n");
        git(&repo, &["switch", "-q", "main"]);
        commit(&repo, "main.txt", "m\n");
        git(&repo, &["merge", "-q", "--no-ff", "-m", "merge x", "x"]);
        let c = commit_changes(&repo, &head(&repo)).unwrap();
        assert_eq!((c.subject.as_str(), c.is_merge), ("merge x", true));
        assert_eq!(c.commits, ["feat: a.txt", "feat: b.txt"]);
        assert_eq!(paths(&c), ["a.txt", "b.txt"]);
    }

    #[test]
    fn only_full_hashes_of_this_repository() {
        let (_tmp, repo, _) = team();
        let full = head(&repo);
        assert!(check_hash(&"aB".repeat(32)).is_ok());
        for bad in ["", "HEAD", "--output=x", &full[..12], &"g".repeat(40)] {
            assert!(check_hash(bad).is_err(), "{bad}");
            assert!(commit_changes(&repo, bad).is_err(), "{bad}");
        }
        assert!(commit_changes(&repo, &"1".repeat(40)).is_err());
    }
}
