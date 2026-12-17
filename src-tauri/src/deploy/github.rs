//! Deployments and releases through the GitHub CLI. Failures are warnings, never errors.

use std::path::Path;

use super::github_json::{parse_deployments, parse_releases, parse_status};
use super::model::Deployment;
use crate::git::run::gh;

/// Environments whose newest deployment gets its status (one `gh api` call each).
pub const MAX_STATUS_CALLS: usize = 10;

fn gh_out(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = gh(repo)
        .args(args)
        .output()
        .map_err(|e| format!("Could not run gh: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let first = err
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("unknown error");
        return Err(format!("gh {} failed: {}", args[0], first.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The newest deployment of each environment gets its state and link (up to `MAX_STATUS_CALLS`).
pub fn fill_latest_states(
    deployments: &mut [Deployment],
    mut status_of: impl FnMut(u64) -> Option<(String, Option<String>)>,
) {
    let mut seen: Vec<String> = Vec::new();
    for d in deployments.iter_mut() {
        if seen.contains(&d.environment) || seen.len() >= MAX_STATUS_CALLS {
            continue;
        }
        seen.push(d.environment.clone());
        if let Some((state, url)) = status_of(d.id) {
            d.state = state;
            d.url = url;
        }
    }
}

/// (deployments newest first, releases, warnings) of `owner/name`.
pub fn fetch_github(repo: &Path, remote: &str) -> (Vec<Deployment>, Vec<Deployment>, Vec<String>) {
    let mut warnings = Vec::new();
    let path = format!("repos/{remote}/deployments?per_page=100");
    let mut deployments = gh_out(repo, &["api", &path])
        .and_then(|json| parse_deployments(&json))
        .unwrap_or_else(|e| {
            warnings.push(e);
            Vec::new()
        });
    fill_latest_states(&mut deployments, |id| {
        let path = format!("repos/{remote}/deployments/{id}/statuses?per_page=1");
        gh_out(repo, &["api", &path]).ok().map(|j| parse_status(&j))
    });
    let fields = "tagName,name,publishedAt,isLatest,isPrerelease";
    let releases = gh_out(
        repo,
        &["release", "list", "--limit", "20", "--json", fields],
    )
    .and_then(|json| parse_releases(&json))
    .unwrap_or_else(|e| {
        warnings.push(e);
        Vec::new()
    });
    (deployments, releases, warnings)
}

#[cfg(test)]
mod tests {
    use super::super::github_json::iso_to_ms;
    use super::*;

    const DEPLOYMENTS: &str = include_str!("../../tests/fixtures/gh_deployments.json");

    #[test]
    fn reads_dates() {
        assert_eq!(iso_to_ms("1970-01-02T00:00:01Z"), 86_401_000);
        assert_eq!(iso_to_ms("2026-12-10T20:35:01Z"), 1_796_934_901_000);
        assert_eq!(iso_to_ms("soon"), 0);
    }

    #[test]
    fn deployments_states_and_links() {
        let mut d = parse_deployments(DEPLOYMENTS).unwrap();
        assert_eq!(d.len(), 4);
        // Vercel: the ref is the commit itself.
        assert_eq!((d[0].git_ref.as_deref(), d[0].production), (None, true));
        assert_eq!(d[1].git_ref.as_deref(), Some("feat/login"));
        assert!(!d[1].production && d[3].production);
        assert_eq!(d[2].description, None);
        let mut asked = Vec::new();
        fill_latest_states(&mut d, |id| {
            asked.push(id);
            (id == 30).then(|| parse_status(include_str!("../../tests/fixtures/gh_statuses.json")))
        });
        // One call per environment: the older Production deployment is not asked.
        assert_eq!(asked, [30, 29, 28]);
        assert_eq!(d[0].state, "success");
        assert_eq!(d[0].url.as_deref(), Some("https://shop-abc.example.app"));
        assert_eq!(
            (d[1].state.as_str(), d[3].state.as_str()),
            ("unknown", "unknown")
        );
        assert_eq!(parse_status("[]"), ("unknown".to_string(), None));
        assert!(parse_deployments("{}").is_err());
    }

    #[test]
    fn releases() {
        let r = parse_releases(include_str!("../../tests/fixtures/gh_releases.json")).unwrap();
        assert_eq!(r[0].environment, "latest");
        assert_eq!(r[0].description.as_deref(), Some("Spring update"));
        assert_eq!(
            (r[1].environment.as_str(), r[1].description.as_deref()),
            ("pre-release", None)
        );
        assert_eq!(
            (r[2].created_ms, r[2].git_ref.as_deref()),
            (0, Some("v1.1.0"))
        );
    }
}
