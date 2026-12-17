//! Open pull requests and their CI state through the GitHub CLI (`gh`), when the project enables it.
//! Missing `gh`, no login or no GitHub remote are warnings for the UI, never errors.

use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PrInfo {
    pub number: u32,
    pub title: String,
    pub head: String,
    pub base: String,
    pub url: String,
    /// pending | success | failure | none
    pub checks: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhPr {
    number: u32,
    title: String,
    head_ref_name: String,
    base_ref_name: String,
    url: String,
    #[serde(default)]
    status_check_rollup: Vec<GhCheck>,
}

/// A CheckRun (`status` + `conclusion`) or a StatusContext (`state`).
#[derive(Deserialize, Default)]
#[serde(default)]
struct GhCheck {
    status: String,
    conclusion: String,
    state: String,
}

const FAILED: [&str; 7] = [
    "FAILURE",
    "ERROR",
    "CANCELLED",
    "TIMED_OUT",
    "ACTION_REQUIRED",
    "STARTUP_FAILURE",
    "STALE",
];

fn checks_state(checks: &[GhCheck]) -> &'static str {
    if checks.is_empty() {
        return "none";
    }
    let failed =
        |c: &GhCheck| FAILED.contains(&c.conclusion.as_str()) || FAILED.contains(&c.state.as_str());
    let pending = |c: &GhCheck| {
        (!c.status.is_empty() && c.status != "COMPLETED")
            || c.state == "PENDING"
            || c.state == "EXPECTED"
    };
    if checks.iter().any(failed) {
        "failure"
    } else if checks.iter().any(pending) {
        "pending"
    } else {
        "success"
    }
}

pub fn parse_prs(json: &str) -> Result<Vec<PrInfo>, String> {
    let prs: Vec<GhPr> =
        serde_json::from_str(json).map_err(|e| format!("Unexpected gh output: {e}"))?;
    Ok(prs
        .into_iter()
        .map(|p| PrInfo {
            checks: checks_state(&p.status_check_rollup).into(),
            number: p.number,
            title: p.title,
            head: p.head_ref_name,
            base: p.base_ref_name,
            url: p.url,
        })
        .collect())
}

pub const PR_FIELDS: &str = "number,title,headRefName,baseRefName,url,statusCheckRollup";

/// Open pull requests of the repository; Err is a warning to show (no `gh`, not logged in…).
pub fn list_prs(repo: &Path) -> Result<Vec<PrInfo>, String> {
    let mut cmd = Command::new("gh");
    cmd.args([
        "pr", "list", "--state", "open", "--limit", "50", "--json", PR_FIELDS,
    ])
    .current_dir(repo)
    .stdin(Stdio::null())
    .env("GH_PROMPT_DISABLED", "1");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            "GitHub CLI (gh) is not installed; pull requests are not shown".to_string()
        }
        _ => format!("Could not run gh: {e}"),
    })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let first = err
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("unknown error");
        return Err(format!("gh pr list failed: {}", first.trim()));
    }
    parse_prs(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_check_rollups() {
        let prs = parse_prs(include_str!("../../tests/fixtures/gh_prs.json")).unwrap();
        let states: Vec<&str> = prs.iter().map(|p| p.checks.as_str()).collect();
        assert_eq!(states, ["success", "pending", "failure", "none"]);
        assert_eq!(
            (prs[0].number, prs[0].head.as_str()),
            (12, "2o/login/step-1")
        );
        assert_eq!(prs[0].base, "feat/login");
        assert!(parse_prs("not json")
            .unwrap_err()
            .starts_with("Unexpected gh output"));
    }

    #[test]
    fn a_folder_without_github_is_a_warning() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list_prs(dir.path()).is_err());
    }
}
