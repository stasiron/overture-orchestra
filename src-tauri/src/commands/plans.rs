//! Plans, orchestrator and plan steps.

use tauri::{AppHandle, Manager, State};

use crate::history::History;
use crate::plan::continue_step::{continue_step, ContinueRequest};
use crate::plan::instructions::check_command;
use crate::plan::limits::{provider_usage as usage_of, ProviderUsage};
use crate::plan::orchestrator::{start_orchestrator, OrchestratorEnv, OrchestratorRequest};
use crate::plan::task::{start_task, TaskContext, TaskRequest};
use crate::plan::{self, Plan, PlanWatcher};
use crate::pty::{SessionInfo, SessionManager};
use crate::state::AppState;
use crate::usage::UsagePaths;
use crate::worktree::WorktreeRegistry;

/// Plans of a project; also (re)starts watching its `.tasks` folders.
#[tauri::command(async)]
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
    let worktrees = registry.for_project(&project_id);
    let wt_paths: Vec<_> = worktrees.iter().map(|w| w.path.clone().into()).collect();
    watcher.sync(&project_id, &plan::plan_dirs(root, &wt_paths));
    let mut plans = plan::list_plans(root, &cfg.agents, &worktrees);
    let skills = crate::skills::catalog(crate::skills::home_dir().as_deref(), root);
    for p in &mut plans {
        plan::check_switches(p, &cfg);
        plan::check_skills(p, &cfg.agents, &skills);
    }
    Ok(plans)
}

/// Starts the project's orchestrator agent with 2O's instructions (no task limit).
#[tauri::command(async)]
pub fn orchestrator_start(
    app: AppHandle,
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    req: OrchestratorRequest,
) -> Result<SessionInfo, String> {
    let data = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let check = check_command(&exe, &state.config_path);
    let home = crate::skills::home_dir();
    let env = OrchestratorEnv {
        data_dir: &data,
        check_command: &check,
        home: home.as_deref(),
    };
    start_orchestrator(&state.snapshot()?, &sessions, &usage, &env, &req)
}

/// Starts a plan step in its own worktree (checks, provider limit unless overridden).
#[tauri::command(async)]
pub fn task_start(
    app: AppHandle,
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    registry: State<'_, WorktreeRegistry>,
    req: TaskRequest,
) -> Result<SessionInfo, String> {
    let cfg = state.snapshot()?;
    let worktree_root = match &cfg.worktree_root {
        Some(root) => root.into(),
        None => app
            .path()
            .app_local_data_dir()
            .map_err(|e| e.to_string())?
            .join("worktrees"),
    };
    let ctx = TaskContext {
        sessions: &sessions,
        usage: &usage,
        registry: &registry,
        worktree_root,
        home: crate::skills::home_dir(),
    };
    start_task(&cfg, &ctx, &req)
}

/// Reopens the step's last agent conversation in its worktree ("Continue step N conversation").
#[tauri::command(async)]
pub fn step_conversation_continue(
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    registry: State<'_, WorktreeRegistry>,
    history: State<'_, History>,
    req: ContinueRequest,
) -> Result<SessionInfo, String> {
    let cfg = state.snapshot()?;
    continue_step(&cfg, &sessions, &usage, &registry, &history, &req)
}

/// Running task sessions and the parallel limit of each provider.
#[tauri::command(async)]
pub fn provider_usage(
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
) -> Result<Vec<ProviderUsage>, String> {
    Ok(usage_of(&state.snapshot()?, &sessions))
}
