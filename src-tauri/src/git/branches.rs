//! Local branches from `git for-each-ref` (one call for names, heads, upstreams and last commits).

use std::path::Path;

use super::conventional::{parse_conventional, CommitInfo};
use super::run::{run_git, GitError};

pub const BRANCH_FORMAT: &str = "--format=%(HEAD)%00%(refname:short)%00%(objectname)%00%(upstream:short)%00%(upstream:track,nobracket)%00%(authorname)%00%(committerdate:unix)%00%(contents:subject)";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RawBranch {
    pub name: String,
    pub head: String,
    pub is_current: bool,
    pub upstream: Option<String>,
    pub ahead_upstream: u32,
    pub behind_upstream: u32,
    /// The upstream branch was deleted on the remote.
    pub upstream_gone: bool,
    pub last_commit: CommitInfo,
}

/// "ahead 2, behind 1" → (2, 1, false); "gone" → (0, 0, true); "" → (0, 0, false).
pub fn parse_track(track: &str) -> (u32, u32, bool) {
    let mut ahead = 0;
    let mut behind = 0;
    for part in track.split(',') {
        let mut words = part.split_whitespace();
        match (words.next(), words.next().and_then(|n| n.parse().ok())) {
            (Some("ahead"), Some(n)) => ahead = n,
            (Some("behind"), Some(n)) => behind = n,
            _ => {}
        }
    }
    (ahead, behind, track.trim() == "gone")
}

/// Parses the output of `git for-each-ref refs/heads` with `BRANCH_FORMAT`; skips malformed lines.
pub fn parse_branches(out: &str) -> Vec<RawBranch> {
    out.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\0').collect();
            let [current, name, head, upstream, track, author, time, subject] = f[..] else {
                return None;
            };
            let (ahead, behind, gone) = parse_track(track);
            let (kind, scope, breaking) = parse_conventional(subject);
            Some(RawBranch {
                name: name.to_string(),
                head: head.to_string(),
                is_current: current == "*",
                upstream: (!upstream.is_empty()).then(|| upstream.to_string()),
                ahead_upstream: ahead,
                behind_upstream: behind,
                upstream_gone: gone,
                last_commit: CommitInfo {
                    hash: head.to_string(),
                    short: head.chars().take(7).collect(),
                    subject: subject.to_string(),
                    author: author.to_string(),
                    time_ms: time.parse::<u64>().unwrap_or(0) * 1000,
                    kind,
                    scope,
                    breaking,
                },
            })
        })
        .collect()
}

pub fn list_branches(repo: &Path) -> Result<Vec<RawBranch>, GitError> {
    let out = run_git(repo, &["for-each-ref", "refs/heads", BRANCH_FORMAT])?;
    Ok(parse_branches(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracking_text() {
        assert_eq!(parse_track("ahead 2, behind 1"), (2, 1, false));
        assert_eq!(parse_track("behind 4"), (0, 4, false));
        assert_eq!(parse_track("gone"), (0, 0, true));
        assert_eq!(parse_track(""), (0, 0, false));
    }

    #[test]
    fn branches_with_and_without_upstream() {
        let out =
            "*\0main\0aaaaaaaaaa\0origin/main\0ahead 1\0Ann\x001700000000\0feat(ui)!: tabs\n \
                   \x002o/login/step-1\0bbbbbbbbbb\0\0\0Bob\x001700000100\0wip\n\
                   broken line\n";
        let b = parse_branches(out);
        assert_eq!(b.len(), 2);
        assert!(b[0].is_current);
        assert_eq!(b[0].upstream.as_deref(), Some("origin/main"));
        assert_eq!((b[0].ahead_upstream, b[0].behind_upstream), (1, 0));
        assert_eq!(b[0].last_commit.kind.as_deref(), Some("feat"));
        assert!(b[0].last_commit.breaking);
        assert_eq!(b[0].last_commit.short, "aaaaaaa");
        assert_eq!(b[0].last_commit.time_ms, 1_700_000_000_000);
        assert_eq!(b[1].name, "2o/login/step-1");
        assert!(!b[1].is_current);
        assert_eq!(b[1].upstream, None);
        assert_eq!(b[1].last_commit.kind, None);
    }
}
