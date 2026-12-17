//! GitHub's deployment, status and release JSON (from `gh api` / `gh release list`).

use serde::Deserialize;

use super::model::{DeploySource, Deployment};

/// "2026-12-10T20:35:01Z" → milliseconds since 1970 (0 when unreadable).
pub fn iso_to_ms(s: &str) -> u64 {
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d), Some(hh), Some(mm), Some(ss)) =
        (n(0, 4), n(5, 7), n(8, 10), n(11, 13), n(14, 16), n(17, 19))
    else {
        return 0;
    };
    // Days from civil (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + hh * 3600 + mm * 60 + ss).unwrap_or(0) * 1000
}

#[derive(Deserialize)]
struct GhDeployment {
    id: u64,
    sha: String,
    #[serde(rename = "ref")]
    git_ref: String,
    environment: String,
    created_at: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    production_environment: bool,
}

pub fn parse_deployments(json: &str) -> Result<Vec<Deployment>, String> {
    let list: Vec<GhDeployment> =
        serde_json::from_str(json).map_err(|e| format!("Unexpected GitHub deployments: {e}"))?;
    Ok(list
        .into_iter()
        .map(|d| Deployment {
            source: DeploySource::GitHub,
            id: d.id,
            production: d.production_environment
                || d.environment.to_lowercase().starts_with("production"),
            // Vercel sends the commit as the ref: no branch to show then.
            git_ref: Some(d.git_ref).filter(|r| r != &d.sha),
            sha: Some(d.sha),
            environment: d.environment,
            state: "unknown".into(),
            url: None,
            created_ms: iso_to_ms(&d.created_at),
            description: d.description.filter(|s| !s.is_empty()),
        })
        .collect())
}

#[derive(Deserialize)]
struct GhStatus {
    state: String,
    #[serde(default)]
    environment_url: Option<String>,
    #[serde(default)]
    target_url: Option<String>,
}

/// The newest status of a deployment: (state, url). No status → ("unknown", None).
pub fn parse_status(json: &str) -> (String, Option<String>) {
    let list: Vec<GhStatus> = serde_json::from_str(json).unwrap_or_default();
    let Some(s) = list.into_iter().next() else {
        return ("unknown".into(), None);
    };
    let state = match s.state.as_str() {
        "success" => "success",
        "error" | "failure" => "failure",
        "inactive" => "inactive",
        "pending" | "queued" | "in_progress" => "pending",
        _ => "unknown",
    };
    let url = [s.environment_url, s.target_url]
        .into_iter()
        .flatten()
        .find(|u| !u.is_empty());
    (state.into(), url)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    is_latest: bool,
    #[serde(default)]
    is_prerelease: bool,
}

/// `gh release list --json tagName,name,publishedAt,isLatest,isPrerelease`; environment = "latest" | "pre-release" | "".
pub fn parse_releases(json: &str) -> Result<Vec<Deployment>, String> {
    let list: Vec<GhRelease> =
        serde_json::from_str(json).map_err(|e| format!("Unexpected gh release output: {e}"))?;
    Ok(list
        .into_iter()
        .map(|r| Deployment {
            source: DeploySource::Release,
            environment: match (r.is_latest, r.is_prerelease) {
                (true, _) => "latest",
                (_, true) => "pre-release",
                _ => "",
            }
            .into(),
            created_ms: r.published_at.as_deref().map_or(0, iso_to_ms),
            description: Some(r.name).filter(|n| !n.is_empty() && n != &r.tag_name),
            git_ref: Some(r.tag_name),
            state: "unknown".into(),
            ..Deployment::default()
        })
        .collect())
}
