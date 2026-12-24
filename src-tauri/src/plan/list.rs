//! All plans of a project, with steps already ticked in their own worktree.

use std::path::Path;
use std::time::UNIX_EPOCH;

use super::load::{load_plan, plan_slug};
use super::repos::{plan_file_in_repo, plan_repos, repo_dir};
use super::{check_plan, Plan};
use crate::config::AgentProfile;
use crate::git::run::run_git;
use crate::worktree::{create::branch_exists, WorktreeRecord};

pub const TASKS_DIR: &str = ".tasks";

fn modified_ms(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

/// Marks steps done in the plan copy inside their own worktree (waiting to be merged).
pub fn mark_done_in_branches(plans: &mut [Plan], worktrees: &[WorktreeRecord]) {
    for wt in worktrees {
        let Some(plan) = plans.iter_mut().find(|p| p.id == wt.plan_id) else {
            continue;
        };
        let copy_path = Path::new(&wt.path).join(plan_file_in_repo(&plan.slug));
        let Ok(text) = std::fs::read_to_string(copy_path) else {
            continue;
        };
        let copy = load_plan(&text, &plan.repo, &plan.slug, &plan.file);
        let done = copy.step(wt.step).is_some_and(|s| s.done);
        if let Some(step) = plan.steps.iter_mut().find(|s| s.id == wt.step) {
            step.done_in_branch = done && !step.done;
        }
    }
}

/// Is `rel` committed in `target`? None when git cannot tell (no repository, no such branch).
pub fn committed_in(dir: &Path, target: &str, rel: &str) -> Option<bool> {
    let out = run_git(dir, &["ls-tree", "--name-only", target, "--", rel]).ok()?;
    Some(!out.is_empty())
}

/// Step worktrees start from the target branch: without the plan there, agents cannot tick steps.
fn warn_if_not_committed(plan: &mut Plan, dir: &Path, rel: &str) {
    if plan.status == "draft" {
        return;
    }
    let target = plan.target_branch.clone().unwrap_or_else(|| "HEAD".into());
    let unfinished = plan.steps.iter().any(|s| !s.done);
    if plan.target_branch.is_some() && unfinished && !branch_exists(dir, &target) {
        // An error here = no repository or no commit yet: nothing to say about branches.
        if let Ok(current) = run_git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]) {
            plan.warnings.insert(
                0,
                format!(
                    "Target branch `{target}` does not exist yet: steps would start from `{current}`. \
                     Ask the orchestrator to create it and commit the plan there."
                ),
            );
        }
        return;
    }
    if committed_in(dir, &target, rel) == Some(false) {
        plan.warnings.insert(
            0,
            format!(
                "The plan is not committed in `{target}`: the steps' worktrees will not have it, \
                 so agents cannot mark their step done. Ask the orchestrator to commit it."
            ),
        );
    }
}

/// Plans of one repository: `.tasks/<slug>.plan.json` directly in its folder.
fn repo_plans(project: &Path, repo: &str, agents: &[AgentProfile]) -> Vec<Plan> {
    let Ok(entries) = std::fs::read_dir(repo_dir(project, repo).join(TASKS_DIR)) else {
        return vec![];
    };
    entries
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let slug = plan_slug(&name)?.to_string();
            let text = std::fs::read_to_string(e.path()).ok()?;
            let rel = plan_file_in_repo(&slug)
                .to_string_lossy()
                .replace('\\', "/");
            let file = if repo.is_empty() {
                rel.clone()
            } else {
                format!("{repo}/{rel}")
            };
            let mut plan = load_plan(&text, repo, &slug, &file);
            check_plan(&mut plan, agents);
            warn_if_not_committed(&mut plan, &repo_dir(project, repo), &rel);
            plan.modified_ms = modified_ms(&e.path());
            Some(plan)
        })
        .collect()
}

/// One plan as it is on disk now, without the board's checks (they ask git).
pub fn read_plan(project: &Path, id: &str) -> Option<Plan> {
    let (repo, slug) = id.rsplit_once('/').unwrap_or(("", id));
    if !plan_repos(project).iter().any(|r| r == repo) {
        return None;
    }
    let file = repo_dir(project, repo).join(plan_file_in_repo(slug));
    let text = std::fs::read_to_string(&file).ok()?;
    Some(load_plan(&text, repo, slug, &file.to_string_lossy()))
}

/// Plans of the project folder and of its submodules; newest first.
pub fn list_plans(
    project: &Path,
    agents: &[AgentProfile],
    worktrees: &[WorktreeRecord],
) -> Vec<Plan> {
    let mut plans: Vec<Plan> = plan_repos(project)
        .iter()
        .flat_map(|r| repo_plans(project, r, agents))
        .collect();
    plans.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then(a.id.cmp(&b.id)));
    mark_done_in_branches(&mut plans, worktrees);
    plans
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
