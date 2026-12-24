//! The Deployments tab of a project's repository, read from its sources and kept for a minute.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use super::aggregate::{build_overview, OverviewInput};
use super::github::fetch_github;
use super::model::DeployOverview;
use super::tags::list_tags;
use crate::config::AppConfig;
use crate::git::candidates::default_branch;
use crate::git::github_status::{github_status, GitHubState};
use crate::git::list_branches;
use crate::git::project::{find_project, repo_path};
use crate::plan::list_plans;

pub const CACHE_MS: u64 = 60_000;
pub const MAX_TAGS: usize = 20;

/// "project|repo" → (taken at, overview).
#[derive(Default)]
pub struct DeployCache(Mutex<HashMap<String, DeployOverview>>);

impl DeployCache {
    /// A cached overview younger than `CACHE_MS`, unless `force`.
    pub fn fresh(&self, key: &str, now_ms: u64, force: bool) -> Option<DeployOverview> {
        let map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.get(key)
            .filter(|o| !force && now_ms.saturating_sub(o.taken_at_ms) < CACHE_MS)
            .cloned()
    }

    pub fn put(&self, key: String, o: DeployOverview) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key, o);
    }
}

pub fn project_overview(
    cfg: &AppConfig,
    project_id: &str,
    repo: &str,
    cache: &DeployCache,
    force: bool,
    now_ms: u64,
) -> Result<DeployOverview, String> {
    let key = format!("{project_id}|{repo}");
    if let Some(o) = cache.fresh(&key, now_ms, force) {
        return Ok(o);
    }
    let project = find_project(cfg, project_id)?;
    let dir = repo_path(project, repo)?;
    let github = github_status(&dir, project.github_enabled);
    let (deployments, releases, mut warnings) = match (&github.state, &github.remote) {
        (GitHubState::Connected, Some(remote)) => fetch_github(&dir, remote),
        _ => (Vec::new(), Vec::new(), Vec::new()),
    };
    let tags = list_tags(&dir, MAX_TAGS).unwrap_or_else(|e| {
        warnings.push(e.to_string());
        Vec::new()
    });
    let mut raw = list_branches(&dir).map_err(|e| e.to_string())?;
    raw.sort_by_key(|b| std::cmp::Reverse(b.last_commit.time_ms));
    let names: Vec<String> = raw.iter().map(|b| b.name.clone()).collect();
    let current = raw.iter().find(|b| b.is_current).map(|b| b.name.as_str());
    let default = default_branch(&dir, &names, current);
    let plans: Vec<_> = list_plans(&PathBuf::from(&project.path), &cfg.agents, &[])
        .into_iter()
        .filter(|p| p.repo == repo)
        .collect();
    let o = build_overview(OverviewInput {
        dir: &dir,
        repo,
        github,
        deployments,
        releases,
        tags,
        plans: &plans,
        default_branch: &default,
        branches: &names,
        warnings,
        now_ms,
    });
    cache.put(key, o.clone());
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_config;
    use crate::config::Project;
    use crate::git::run_git;

    #[test]
    fn local_project_without_github_shows_tags_and_is_cached() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        for args in [
            &["init", "-q", "-b", "main"][..],
            &["config", "user.email", "t@example.com"],
            &["config", "user.name", "t"],
            &["commit", "-q", "--allow-empty", "-m", "first"],
            &["tag", "v1"],
        ] {
            run_git(d, args).unwrap();
        }
        let mut cfg = default_config();
        cfg.projects = vec![Project {
            id: "p".into(),
            name: "P".into(),
            path: d.to_string_lossy().into(),
            color: "#fff".into(),
            github_enabled: true,
            trust_agy_worktrees: None,
            hide_ai: false,
            auto_fetch: true,
            learning: true,
        }];
        let cache = DeployCache::default();
        let o = project_overview(&cfg, "p", "", &cache, false, 1_000).unwrap();
        assert_eq!(o.github.state, GitHubState::NoRemote);
        assert!(o.environments.is_empty() && o.matrix.is_empty());
        assert_eq!(o.tags[0].git_ref.as_deref(), Some("v1"));
        run_git(d, &["tag", "v2"]).unwrap();
        let cached = project_overview(&cfg, "p", "", &cache, false, 30_000).unwrap();
        assert_eq!((cached.tags.len(), cached.taken_at_ms), (1, 1_000));
        let forced = project_overview(&cfg, "p", "", &cache, true, 30_000).unwrap();
        assert_eq!(forced.tags.len(), 2);
        assert_eq!(
            project_overview(&cfg, "p", "", &cache, false, 95_000)
                .unwrap()
                .taken_at_ms,
            95_000
        );
    }
}
