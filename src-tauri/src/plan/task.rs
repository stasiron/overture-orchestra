//! Starting a plan step: checks, provider limit, worktree, prompt, Task session.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::limits::{orchestrator_working, running_steps};
use super::prompt::{fill_task_prompt, PromptVars};
use super::repos::{plan_file_in_repo, repo_dir};
use super::{can_start, list_plans};
use crate::command::{self, assigns_ids, conversation_args, ConversationMode, Vars};
use crate::config::AppConfig;
use crate::launch::session_skills::{resolve_session, step_board_choice};
use crate::launch::{add_agent_settings, manual_meta};
use crate::pty::{SessionInfo, SessionKind, SessionManager};
use crate::usage::UsagePaths;
use crate::worktree::{ensure_worktree, WorktreeRegistry};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TaskRequest {
    pub project_id: String,
    /// Plan id: "<slug>" or "<repo>/<slug>".
    pub plan_id: String,
    pub step: u32,
    pub cols: u16,
    pub rows: u16,
    /// The human confirmed "Run anyway" over the provider's parallel limit.
    pub override_limit: bool,
}

/// Where 2O and its stores live, for starting tasks.
pub struct TaskContext<'a> {
    pub sessions: &'a SessionManager,
    pub usage: &'a UsagePaths,
    pub registry: &'a WorktreeRegistry,
    pub worktree_root: PathBuf,
    pub home: Option<PathBuf>,
}

pub fn start_task(
    cfg: &AppConfig,
    ctx: &TaskContext,
    req: &TaskRequest,
) -> Result<SessionInfo, String> {
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == req.project_id)
        .ok_or_else(|| format!("Project not found: {}", req.project_id))?;
    let repo = Path::new(&project.path);
    let plans = list_plans(repo, &cfg.agents, &ctx.registry.for_project(&project.id));
    let plan = plans
        .iter()
        .find(|p| p.id == req.plan_id)
        .ok_or_else(|| format!("Plan not found: {}", req.plan_id))?;
    let working = orchestrator_working(&ctx.sessions.list(), &project.id);
    can_start(plan, req.step, &running_steps(ctx.sessions), working)?;
    let step = plan.step(req.step).ok_or("Step not found")?;
    let agent = cfg.agent_to_start(&step.agent_id, step.effort.as_deref())?;
    let limit = cfg.parallel_limits.for_provider(&agent.provider);
    if !req.override_limit && ctx.sessions.running_tasks(&agent.provider) >= limit as usize {
        return Err(format!(
            "Limit reached: {limit} {:?} tasks are already running",
            agent.provider
        ));
    }
    let (wt, _warnings) = ensure_worktree(
        &repo_dir(repo, &plan.repo),
        &ctx.worktree_root,
        ctx.registry,
        &project.id,
        plan,
        req.step,
    )
    .map_err(|e| e.to_string())?;
    let plan_path = Path::new(&wt.path)
        .join(plan_file_in_repo(&plan.slug))
        .to_string_lossy()
        .to_string();
    let board = step_board_choice(ctx.usage, &project.id, &plan.id, req.step);
    let resolved = resolve_session(
        cfg,
        ctx.home.as_deref(),
        project,
        agent,
        Some(step),
        board,
        None,
    );
    let vars = PromptVars {
        step: req.step,
        plan_path: &plan_path,
        plan_title: &plan.title,
        project_name: &project.name,
        branch: &wt.branch,
        skills: &resolved.prompt_skills,
        mode_sentences: &resolved.mode_sentences,
    };
    let prompt = fill_task_prompt(&cfg.task_prompt_template, &vars);
    let mut spec = command::build(
        agent,
        &Vars {
            prompt: Some(prompt),
            file: None,
            effort: step.effort.clone(),
        },
        Path::new(&wt.path),
    )
    .map_err(|e| e.to_string())?;
    let new_id = assigns_ids(&agent.provider).then(|| uuid::Uuid::new_v4().to_string());
    spec.args.extend(conversation_args(
        &agent.provider,
        &ConversationMode::New,
        new_id.as_deref(),
    ));
    let mut meta = manual_meta(project, Some(agent));
    meta.skills = resolved.choice;
    add_agent_settings(cfg, &mut spec, &mut meta, ctx.usage);
    meta.kind = SessionKind::Task;
    meta.plan_id = Some(plan.id.clone());
    if step.effort.is_some() {
        meta.effort = step.effort.clone();
    }
    meta.step = Some(req.step);
    meta.branch = Some(wt.branch.clone());
    meta.title = format!("Step {} · {}", req.step, agent.label);
    meta.conversation_id = new_id;
    meta.has_history = true;
    let limit = (!req.override_limit).then_some(limit);
    ctx.sessions
        .start(spec, meta, req.cols, req.rows, limit)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "task_switch_tests.rs"]
mod switch_tests;
#[cfg(test)]
#[path = "task_tests.rs"]
mod tests;
