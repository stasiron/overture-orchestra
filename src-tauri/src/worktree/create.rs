use std::path::{Path, PathBuf};

use super::registry::{WorktreeRecord, WorktreeRegistry};
use crate::git::{run_git, GitError};
use crate::plan::Plan;
use crate::pty::now_ms;

#[derive(Debug, thiserror::Error)]
pub enum WorktreeError {
    #[error(transparent)]
    Git(#[from] GitError),
    #[error("Could not save the worktree list: {0}")]
    Registry(String),
}

pub fn branch_name(slug: &str, step: u32) -> String {
    format!("2o/{slug}/step-{step}")
}

/// `<root>/<project id>/<plan id>/step-<n>` (a submodule plan id adds a folder level).
pub fn worktree_path(root: &Path, project_id: &str, plan_id: &str, step: u32) -> PathBuf {
    root.join(project_id)
        .join(plan_id)
        .join(format!("step-{step}"))
}

pub fn branch_exists(repo: &Path, branch: &str) -> bool {
    let r = format!("refs/heads/{branch}");
    run_git(repo, &["rev-parse", "--verify", "--quiet", &r]).is_ok()
}

/// Base branch: the plan's target branch if it exists here, else the current branch (with a warning).
fn base_branch(repo: &Path, plan: &Plan) -> Result<(String, Vec<String>), GitError> {
    if let Some(tb) = plan
        .target_branch
        .as_deref()
        .filter(|b| branch_exists(repo, b))
    {
        return Ok((tb.to_string(), vec![]));
    }
    let current = run_git(repo, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let warning = match &plan.target_branch {
        Some(tb) => format!("Target branch {tb} does not exist; the step starts from {current}"),
        None => format!("The plan has no target branch; the step starts from {current}"),
    };
    Ok((current, vec![warning]))
}

/// Creates (or reuses) the worktree of a plan step; `repo` is the plan's repository folder.
pub fn ensure_worktree(
    repo: &Path,
    root: &Path,
    registry: &WorktreeRegistry,
    project_id: &str,
    plan: &Plan,
    step: u32,
) -> Result<(WorktreeRecord, Vec<String>), WorktreeError> {
    if let Some(r) = registry.find(project_id, &plan.id, step) {
        if Path::new(&r.path).is_dir() {
            return Ok((r, vec![]));
        }
    }
    let branch = branch_name(&plan.slug, step);
    let path = worktree_path(root, project_id, &plan.id, step);
    let (base, warnings) = base_branch(repo, plan)?;
    let p = path.to_string_lossy().to_string();
    if !path.is_dir() {
        if branch_exists(repo, &branch) {
            run_git(repo, &["worktree", "add", &p, &branch])?;
        } else {
            run_git(repo, &["worktree", "add", "-b", &branch, &p, &base])?;
        }
    }
    let record = WorktreeRecord {
        project_id: project_id.into(),
        plan_id: plan.id.clone(),
        repo: plan.repo.clone(),
        step,
        branch,
        base,
        path: p,
        created_at_ms: now_ms(),
    };
    registry
        .put(record.clone())
        .map_err(WorktreeError::Registry)?;
    Ok((record, warnings))
}
