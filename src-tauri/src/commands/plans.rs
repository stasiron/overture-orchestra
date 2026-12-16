//! Plans, orchestrator and plan steps.

use tauri::State;

use crate::plan::{self, Plan, PlanWatcher};
use crate::state::AppState;
use crate::worktree::WorktreeRegistry;

/// Plans of a project; also (re)starts watching its `.tasks` folders.
#[tauri::command]
pub fn plans_list(
    state: State<'_, AppState>,
    registry: State<'_, WorktreeRegistry>,
    watcher: State<'_, PlanWatcher>,
    project_id: String,
) -> Result<Vec<Plan>, String> {
    let cfg = state.snapshot()?;
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| format!("Project not found: {project_id}"))?;
    let root = std::path::Path::new(&project.path);
    let agents: Vec<String> = cfg.agents.iter().map(|a| a.id.clone()).collect();
    let worktrees = registry.for_project(&project_id);
    let wt_paths: Vec<_> = worktrees.iter().map(|w| w.path.clone().into()).collect();
    watcher.sync(&project_id, &plan::plan_dirs(root, &wt_paths));
    Ok(plan::list_plans(root, &agents, &worktrees))
}
