//! Branches on the server, as the last fetch left them in `refs/remotes`. Reads only.

use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Serialize;

use super::conventional::{parse_conventional, CommitInfo};
use super::run::{run_git, GitError};

const REMOTES: &str = "refs/remotes/";

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RemoteBranch {
    /// Full name (`refs/remotes/origin/x`): a local branch may be called `origin/x` too.
    pub ref_name: String,
    pub remote: String,
    /// Name on the server (`x`).
    pub name: String,
    pub head: String,
    pub last_commit: CommitInfo,
    /// The local branch that tracks it, else the one with the same name.
    pub local: Option<String>,
    pub ahead_base: u32,
    pub behind_base: u32,
    pub merged: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RemoteOverview {
    /// Full ref of the server's default branch.
    pub base: Option<String>,
    pub branches: Vec<RemoteBranch>,
    pub last_fetch_ms: Option<u64>,
}

/// `origin/HEAD` → `origin/main` → `origin/master`, whichever exists.
fn remote_base(repo: &Path) -> Option<String> {
    let head = run_git(repo, &["symbolic-ref", "refs/remotes/origin/HEAD"]).ok();
    head.into_iter()
        .chain(["main", "master"].map(|b| format!("{REMOTES}origin/{b}")))
        .find(|r| run_git(repo, &["rev-parse", "--verify", "--quiet", r]).is_ok())
}

/// `refs/remotes/<remote>/<name>` → (remote, name). A remote's own name may contain "/".
fn split_ref<'a>(full: &'a str, remotes: &[&str]) -> Option<(&'a str, &'a str)> {
    let short = full.strip_prefix(REMOTES)?;
    let known = remotes
        .iter()
        .filter(|r| short.strip_prefix(**r).is_some_and(|x| x.starts_with('/')))
        .map(|r| r.len())
        .max();
    let at = known.or_else(|| short.find('/'))?;
    Some((&short[..at], &short[at + 1..]))
}

/// `locals`: (name, full upstream ref or "").
fn local_of(full: &str, name: &str, locals: &[(&str, &str)]) -> Option<String> {
    let tracks = |l: &&(&str, &str)| l.1 == full;
    locals
        .iter()
        .find(|l| l.0 == name && tracks(l))
        .or_else(|| locals.iter().find(tracks))
        .or_else(|| locals.iter().find(|l| l.0 == name))
        .map(|l| l.0.to_string())
}

fn parse_branch(line: &str, remotes: &[&str], locals: &[(&str, &str)]) -> Option<RemoteBranch> {
    let [full, symref, head, author, time, counts, subject] =
        line.split('\0').collect::<Vec<_>>()[..]
    else {
        return None;
    };
    if !symref.is_empty() {
        return None;
    }
    let (remote, name) = split_ref(full, remotes)?;
    let (ahead, behind) = counts
        .split_once(' ')
        .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
        .unwrap_or((0, 0));
    let (kind, scope, breaking) = parse_conventional(subject);
    Some(RemoteBranch {
        ref_name: full.into(),
        remote: remote.into(),
        name: name.into(),
        head: head.into(),
        last_commit: CommitInfo {
            hash: head.into(),
            short: head.chars().take(7).collect(),
            subject: subject.into(),
            author: author.into(),
            time_ms: time.parse::<u64>().unwrap_or(0) * 1000,
            kind,
            scope,
            breaking,
        },
        local: local_of(full, name, locals),
        ahead_base: ahead,
        behind_base: behind,
        // A branch at the base's own commit is fresh, not merged (as for local branches).
        merged: ahead == 0 && behind > 0,
    })
}

/// When `FETCH_HEAD` was last written.
fn last_fetch_ms(repo: &Path) -> Option<u64> {
    let file = run_git(repo, &["rev-parse", "--git-path", "FETCH_HEAD"]).ok()?;
    let time = std::fs::metadata(repo.join(file)).ok()?.modified().ok()?;
    u64::try_from(time.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
}

/// Newest branch first. A repository without a server gives an empty list.
pub fn remote_overview(repo: &Path) -> Result<RemoteOverview, GitError> {
    let base = remote_base(repo);
    let counts = base
        .as_ref()
        .map_or(String::new(), |b| format!("%(ahead-behind:{b})"));
    let format = format!(
        "--format=%(refname)%00%(symref)%00%(objectname)%00%(authorname)%00%(committerdate:unix)%00{counts}%00%(contents:subject)"
    );
    let sort = "--sort=-committerdate";
    let out = run_git(repo, &["for-each-ref", sort, &format, "refs/remotes"])?;
    let locals = "--format=%(refname:lstrip=2)%00%(upstream)";
    let locals = run_git(repo, &["for-each-ref", locals, "refs/heads"])?;
    let locals: Vec<_> = locals.lines().filter_map(|l| l.split_once('\0')).collect();
    let remotes = run_git(repo, &["remote"])?;
    let remotes: Vec<&str> = remotes.lines().collect();
    Ok(RemoteOverview {
        base,
        branches: out
            .lines()
            .filter_map(|l| parse_branch(l, &remotes, &locals))
            .collect(),
        last_fetch_ms: last_fetch_ms(repo),
    })
}

#[cfg(test)]
#[path = "remote_tests.rs"]
pub(super) mod tests;
