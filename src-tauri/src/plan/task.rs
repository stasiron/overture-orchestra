//! Starting a plan step: checks, provider limit, worktree, prompt, Task session.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::limits::running_steps;
use super::{can_start, list_plans};
use crate::command::{self, assigns_ids, conversation_args, ConversationMode, Vars};
use crate::config::AppConfig;
use crate::launch::{add_status_line, manual_meta};
use crate::pty::{SessionInfo, SessionKind, SessionManager};
use crate::usage::UsagePaths;
use crate::worktree::{ensure_worktree, WorktreeRegistry};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TaskRequest {
    pub project_id: String,
    pub plan_slug: String,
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
}

pub struct PromptVars<'a> {
    pub step: u32,
    pub plan_path: &'a str,
    pub plan_title: &'a str,
    pub project_name: &'a str,
    pub branch: &'a str,
}

pub fn fill_task_prompt(template: &str, v: &PromptVars) -> String {
    template
        .replace("{step}", &v.step.to_string())
        .replace("{plan_path}", v.plan_path)
        .replace("{plan_title}", v.plan_title)
        .replace("{project_name}", v.project_name)
        .replace("{branch}", v.branch)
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
    let agent_ids: Vec<String> = cfg.agents.iter().map(|a| a.id.clone()).collect();
    let plans = list_plans(repo, &agent_ids, &ctx.registry.for_project(&project.id));
    let plan = plans
        .iter()
        .find(|p| p.slug == req.plan_slug)
        .ok_or_else(|| format!("Plan not found: {}", req.plan_slug))?;
    can_start(plan, req.step, &running_steps(ctx.sessions))?;
    let step = plan.step(req.step).ok_or("Step not found")?;
    let agent_id = step.agent_id.as_deref().unwrap_or_default();
    let agent = cfg
        .agents
        .iter()
        .find(|a| a.id == agent_id)
        .ok_or_else(|| format!("Agent not found: {agent_id}"))?;
    let limit = cfg.parallel_limits.for_provider(&agent.provider);
    if !req.override_limit && ctx.sessions.running_tasks(&agent.provider) >= limit as usize {
        return Err(format!(
            "Limit reached: {limit} {:?} tasks are already running",
            agent.provider
        ));
    }
    let (wt, _warnings) = ensure_worktree(
        repo,
        &ctx.worktree_root,
        ctx.registry,
        &project.id,
        plan,
        req.step,
    )
    .map_err(|e| e.to_string())?;
    let plan_path = Path::new(&wt.path)
        .join(&plan.file)
        .to_string_lossy()
        .to_string();
    let vars = PromptVars {
        step: req.step,
        plan_path: &plan_path,
        plan_title: &plan.title,
        project_name: &project.name,
        branch: &wt.branch,
    };
    let prompt = fill_task_prompt(&cfg.task_prompt_template, &vars);
    let mut spec = command::build(
        agent,
        &Vars {
            prompt: Some(prompt),
            file: None,
            effort: None,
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
    add_status_line(
        &mut spec,
        Some(&agent.provider),
        ctx.usage.settings.as_deref(),
    );
    let mut meta = manual_meta(project, Some(agent));
    meta.kind = SessionKind::Task;
    meta.plan_slug = Some(plan.slug.clone());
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
#[path = "task_tests.rs"]
mod tests;
