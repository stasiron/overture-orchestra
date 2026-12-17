//! Git tags as release markers, newest first.

use std::path::Path;

use super::model::{DeploySource, Deployment};
use crate::git::run::{run_git, GitError};

const FORMAT: &str =
    "--format=%(refname:short)%00%(objectname)%00%(*objectname)%00%(creatordate:unix)%00%(contents:subject)";

/// Lines of `for-each-ref refs/tags` in `FORMAT`; an annotated tag points at its commit (`*objectname`).
pub fn parse_tags(out: &str) -> Vec<Deployment> {
    out.lines()
        .filter_map(|line| {
            let [name, object, peeled, time, subject] = line.split('\0').collect::<Vec<_>>()[..]
            else {
                return None;
            };
            let sha = if peeled.is_empty() { object } else { peeled };
            Some(Deployment {
                source: DeploySource::Tag,
                git_ref: Some(name.into()),
                sha: Some(sha.into()),
                state: "unknown".into(),
                created_ms: time.parse::<u64>().unwrap_or(0) * 1000,
                description: Some(subject.to_string()).filter(|s| !s.is_empty()),
                ..Deployment::default()
            })
        })
        .collect()
}

pub fn list_tags(repo: &Path, limit: usize) -> Result<Vec<Deployment>, GitError> {
    let count = format!("--count={limit}");
    let out = run_git(
        repo,
        &[
            "for-each-ref",
            "refs/tags",
            "--sort=-creatordate",
            &count,
            FORMAT,
        ],
    )?;
    Ok(parse_tags(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotated_tags_point_at_their_commit() {
        let out = "v2\0tagobj\0commit2\x001700000000\0Release 2\nv1\0commit1\0\x001\0\nbad\n";
        let t = parse_tags(out);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].sha.as_deref(), Some("commit2"));
        assert_eq!(t[0].description.as_deref(), Some("Release 2"));
        assert_eq!(
            (t[1].sha.as_deref(), t[1].created_ms),
            (Some("commit1"), 1000)
        );
        assert_eq!(t[1].description, None);
    }
}
