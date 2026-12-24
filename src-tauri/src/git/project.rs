//! The Git tab's entry points for a project: which repositories it has and their snapshots.

use std::path::PathBuf;

use super::snapshot::{take_snapshot, RepoSnapshot, SnapshotCache, SnapshotInput};
use crate::config::{AppConfig, Project};
use crate::plan::list_plans;
use crate::plan::repos::{plan_repos, repo_dir};
use crate::worktree::WorktreeRecord;

pub fn find_project<'a>(cfg: &'a AppConfig, project_id: &str) -> Result<&'a Project, String> {
    cfg.projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| format!("Project not found: {project_id}"))
}

/// The folder of one of the project's repositories ("" = the project folder, else a submodule).
pub fn repo_path(project: &Project, repo: &str) -> Result<PathBuf, String> {
    let root = PathBuf::from(&project.path);
    if !plan_repos(&root).iter().any(|r| r == repo) {
        return Err(format!("{repo} is not a repository of {}", project.name));
    }
    Ok(repo_dir(&root, repo))
}

/// Branch names come from the UI; one starting with "-" would be read as a git option.
pub fn check_branch(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.starts_with('-') {
        return Err(format!("Invalid branch name: {name}"));
    }
    Ok(name)
}

pub fn project_snapshot(
    cfg: &AppConfig,
    records: &[WorktreeRecord],
    project_id: &str,
    repo: &str,
    cache: &SnapshotCache,
    now_ms: u64,
) -> Result<RepoSnapshot, String> {
    let project = find_project(cfg, project_id)?;
    let dir = repo_path(project, repo)?;
    let records: Vec<WorktreeRecord> = records.iter().filter(|r| r.repo == repo).cloned().collect();
    let plans: Vec<_> = list_plans(&PathBuf::from(&project.path), &cfg.agents, &records)
        .into_iter()
        .filter(|p| p.repo == repo)
        .collect();
    let input = SnapshotInput {
        dir: &dir,
        repo,
        records: &records,
        plans: &plans,
        now_ms,
    };
    take_snapshot(&input, cache).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_project_repositories_and_safe_branch_names() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(".gitmodules"),
            "[submodule \"g\"]\n\tpath = game\n",
        )
        .unwrap();
        let p = Project {
            path: dir.path().to_string_lossy().into(),
            name: "PG".into(),
            id: "p".into(),
            color: "#fff".into(),
            github_enabled: false,
            trust_agy_worktrees: None,
            hide_ai: false,
            auto_fetch: true,
            learning: true,
        };
        assert_eq!(repo_path(&p, "game").unwrap(), dir.path().join("game"));
        assert!(repo_path(&p, "").is_ok());
        assert!(repo_path(&p, "../other").is_err());
        assert!(check_branch("--output=x").is_err());
        assert_eq!(check_branch("2o/a/step-1"), Ok("2o/a/step-1"));
    }
}
