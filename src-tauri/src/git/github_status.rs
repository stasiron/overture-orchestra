//! Is the repository connected to GitHub? Remote from `git remote -v`, login from the exit code of
//! `gh auth status` (its output, which names the account, is neither read nor kept).

use std::path::Path;
use std::process::Stdio;

use serde::Serialize;

use super::github::gh;
use super::run::run_git;

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum GitHubState {
    /// GitHub is switched off in the project settings.
    Off,
    NoRemote,
    NoCli,
    SignedOut,
    Connected,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GitHubStatus {
    pub state: GitHubState,
    /// "owner/name" of the GitHub remote.
    pub remote: Option<String>,
}

/// "owner/name" from an https, ssh or scp-style GitHub address.
pub fn parse_github_url(url: &str) -> Option<String> {
    let rest = [
        "https://github.com/",
        "http://github.com/",
        "ssh://git@github.com/",
        "git@github.com:",
    ]
    .iter()
    .find_map(|p| url.strip_prefix(p))?;
    let rest = rest.trim_end_matches('/').trim_end_matches(".git");
    let mut parts = rest.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(o), Some(n), None) if !o.is_empty() && !n.is_empty() => Some(format!("{o}/{n}")),
        _ => None,
    }
}

/// The GitHub remote from `git remote -v`, `origin` first.
pub fn github_remote(remotes: &str) -> Option<String> {
    let found: Vec<(&str, String)> = remotes
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let name = it.next()?;
            Some((name, parse_github_url(it.next()?)?))
        })
        .collect();
    found
        .iter()
        .find(|(n, _)| *n == "origin")
        .or(found.first())
        .map(|(_, r)| r.clone())
}

pub fn github_status(repo: &Path, enabled: bool) -> GitHubStatus {
    let remote = run_git(repo, &["remote", "-v"])
        .ok()
        .and_then(|r| github_remote(&r));
    // No GitHub remote matters more than the project setting: there is nothing to switch on.
    let state = if remote.is_none() {
        GitHubState::NoRemote
    } else if !enabled {
        GitHubState::Off
    } else {
        let mut cmd = gh(repo);
        cmd.args(["auth", "status", "--hostname", "github.com"])
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        match cmd.status() {
            Err(_) => GitHubState::NoCli,
            Ok(s) if s.success() => GitHubState::Connected,
            Ok(_) => GitHubState::SignedOut,
        }
    };
    GitHubStatus { state, remote }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_status_reads_remote_addresses() {
        for url in [
            "https://github.com/o/r.git",
            "git@github.com:o/r.git",
            "ssh://git@github.com/o/r",
            "https://github.com/o/r/",
        ] {
            assert_eq!(parse_github_url(url).as_deref(), Some("o/r"), "{url}");
        }
        assert_eq!(parse_github_url("https://gitlab.com/o/r.git"), None);
        assert_eq!(parse_github_url("https://github.com/o"), None);
        let remotes = "fork\thttps://github.com/me/r.git (fetch)\norigin\tgit@github.com:o/r.git (fetch)\nlab\thttps://gitlab.com/x/y (fetch)\n";
        assert_eq!(github_remote(remotes).as_deref(), Some("o/r"));
        assert_eq!(github_remote("lab\thttps://gitlab.com/x/y (fetch)"), None);
    }

    #[test]
    fn github_status_no_remote_comes_before_off() {
        let dir = tempfile::tempdir().unwrap();
        run_git(dir.path(), &["init", "-q"]).unwrap();
        assert_eq!(github_status(dir.path(), true).state, GitHubState::NoRemote);
        assert_eq!(
            github_status(dir.path(), false).state,
            GitHubState::NoRemote
        );
        run_git(
            dir.path(),
            &["remote", "add", "origin", "https://github.com/o/r.git"],
        )
        .unwrap();
        let off = github_status(dir.path(), false);
        assert_eq!(
            (off.state, off.remote.as_deref()),
            (GitHubState::Off, Some("o/r"))
        );
    }
}
