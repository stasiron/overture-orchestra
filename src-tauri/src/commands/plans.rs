//! Plans, orchestrator and plan steps.

use tauri::{AppHandle, Manager, State};

use crate::plan::orchestrator::{start_orchestrator, OrchestratorRequest};
use crate::plan::{self, Plan, PlanWatcher};
use crate::pty::{SessionInfo, SessionManager};
use crate::state::AppState;
use crate::usage::UsagePaths;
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

/// Starts the project's orchestrator agent with 2O's instructions (no task limit).
#[tauri::command]
pub fn orchestrator_start(
    app: AppHandle,
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    req: OrchestratorRequest,
) -> Result<SessionInfo, String> {
    let data = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    start_orchestrator(&state.snapshot()?, &sessions, &usage, &data, &req)
}
