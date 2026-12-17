//! Deployments grouped by environment, and which local branches each environment already has.

use std::path::Path;

use super::model::{DeployOverview, Deployment, EnvironmentView, MatrixCell, MatrixRow};
use super::notes::extract_notes;
use crate::git::github_status::GitHubStatus;
use crate::git::run::run_git;
use crate::plan::Plan;

pub const MAX_HISTORY: usize = 30;
pub const MAX_MATRIX_BRANCHES: usize = 20;

pub struct OverviewInput<'a> {
    pub dir: &'a Path,
    pub repo: &'a str,
    pub github: GitHubStatus,
    /// Newest first.
    pub deployments: Vec<Deployment>,
    pub releases: Vec<Deployment>,
    pub tags: Vec<Deployment>,
    pub plans: &'a [Plan],
    pub default_branch: &'a str,
    /// Local branches, most recently changed first.
    pub branches: &'a [String],
    pub warnings: Vec<String>,
    pub now_ms: u64,
}

/// Environments in first-seen order, production ones first.
pub fn group(deployments: Vec<Deployment>) -> Vec<(String, Vec<Deployment>)> {
    let mut groups: Vec<(String, Vec<Deployment>)> = Vec::new();
    for d in deployments {
        match groups.iter_mut().find(|(n, _)| *n == d.environment) {
            Some((_, list)) => list.push(d),
            None => groups.push((d.environment.clone(), vec![d])),
        }
    }
    groups.sort_by_key(|(_, list)| !list[0].production);
    groups
}

fn branch_list(dir: &Path, flag: &str, sha: &str) -> Option<Vec<String>> {
    run_git(dir, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).ok()?;
    let out = run_git(dir, &["branch", flag, sha, "--format=%(refname:short)"]).ok()?;
    Some(out.lines().map(String::from).collect())
}

pub fn build_overview(input: OverviewInput) -> DeployOverview {
    let dir = input.dir;
    let mut warnings = input.warnings;
    let mut environments = Vec::new();
    // Per environment: local branches whose head the deployed commit already has.
    let mut merged: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for (name, mut history) in group(input.deployments) {
        history.truncate(MAX_HISTORY);
        let sha = history[0].sha.clone().unwrap_or_default();
        merged.push((name.clone(), branch_list(dir, "--merged", &sha)));
        environments.push(EnvironmentView {
            production: history[0].production,
            latest: history[0].clone(),
            branches_containing: branch_list(dir, "--contains", &sha),
            history,
            name,
        });
    }
    let missing = merged.iter().filter(|(_, m)| m.is_none()).count();
    if missing > 0 {
        warnings.push(format!(
            "The deployed commit of {missing} environment(s) is not in the local repository; run git fetch to compare branches"
        ));
    }
    let mut rows: Vec<&String> = input
        .branches
        .iter()
        .filter(|b| *b == input.default_branch)
        .collect();
    rows.extend(input.branches.iter().filter(|b| *b != input.default_branch));
    rows.truncate(MAX_MATRIX_BRANCHES);
    let matrix = if environments.is_empty() {
        Vec::new()
    } else {
        rows.into_iter()
            .map(|b| MatrixRow {
                branch: b.clone(),
                cells: merged
                    .iter()
                    .map(|(env, m)| MatrixCell {
                        env: env.clone(),
                        contains: m.as_ref().map(|list| list.contains(b)),
                    })
                    .collect(),
            })
            .collect()
    };
    DeployOverview {
        repo: input.repo.to_string(),
        github: input.github,
        environments,
        releases: input.releases,
        tags: input.tags,
        matrix,
        notes: extract_notes(input.plans),
        warnings,
        taken_at_ms: input.now_ms,
    }
}
