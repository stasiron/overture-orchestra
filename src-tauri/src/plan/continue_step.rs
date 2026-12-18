//! "Continue step N conversation": the step's last agent conversation opened again in the
//! step's worktree (e.g. the orchestrator found a bug in the step). The human clicks it.

use std::path::Path;

use serde::Deserialize;

use super::limits::{orchestrator_working, running_steps, ORCHESTRATOR_WORKING};
use super::list_plans;
use super::model::PlanStep;
use crate::command::CommandSpec;
use crate::config::AppConfig;
use crate::history::{History, HistoryRecord};
use crate::launch::{plan_in_folder, reopen_mode, FolderStart};
use crate::pty::{SessionInfo, SessionKind, SessionManager};
use crate::usage::UsagePaths;
use crate::worktree::{WorktreeRecord, WorktreeRegistry};

/// Until the front fits the terminal to its pane.
const COLS: u16 = 120;
const ROWS: u16 = 30;

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ContinueRequest {
    pub project_id: String,
    /// Plan id: "<slug>" or "<repo>/<slug>".
    pub plan_id: String,
    pub step: u32,
}

/// The step's latest agent session in its worktree, with the conversation id any record
/// of that session knew. Records from another folder are skipped: a Claude conversation
/// opens only in its own folder (older records without a folder still count).
pub fn last_conversation(
    records: &[HistoryRecord],
    req: &ContinueRequest,
    worktree: &Path,
) -> Option<HistoryRecord> {
    let last = records
        .iter()
        .filter(|r| {
            r.project_id == req.project_id
                && r.plan_id.as_deref() == Some(req.plan_id.as_str())
                && r.step == Some(req.step)
                && r.agent_id.is_some()
                && r.cwd.as_deref().is_none_or(|c| Path::new(c) == worktree)
        })
        .max_by_key(|r| r.ts_ms)?;
    let known = records
        .iter()
        .filter(|r| r.session_id == last.session_id)
        .find_map(|r| r.conversation_id.clone());
    Some(HistoryRecord {
        conversation_id: last.conversation_id.clone().or(known),
        ..last.clone()
    })
}

/// What to run: the conversation reopened (Claude by id, otherwise the latest in the
/// worktree) as a session of the same step. `step` gives the level when the agent is the step's.
pub fn plan_continue(
    cfg: &AppConfig,
    usage: &UsagePaths,
    req: &ContinueRequest,
    worktree: Option<&WorktreeRecord>,
    records: &[HistoryRecord],
    step: Option<&PlanStep>,
) -> Result<(CommandSpec, SessionInfo), String> {
    let n = req.step;
    let wt = worktree
        .filter(|w| Path::new(&w.path).is_dir())
        .ok_or_else(|| format!("Step {n} has no worktree; run the step instead"))?;
    let path = Path::new(&wt.path);
    let last = last_conversation(records, req, path)
        .ok_or_else(|| format!("No conversation of step {n} in 2O's history"))?;
    let probe = SessionInfo {
        agent_id: last.agent_id.clone(),
        conversation_id: last.conversation_id.clone(),
        // A step session starts with the step's task, so its conversation has messages.
        has_history: true,
        ..Default::default()
    };
    let (conversation, keep_id) = reopen_mode(&probe);
    let agent_id = last.agent_id.as_deref();
    let label = cfg
        .agents
        .iter()
        .find(|a| Some(a.id.as_str()) == agent_id)
        .map_or("agent", |a| a.label.as_str());
    let effort = step
        .filter(|s| Some(s.agent_id.as_str()) == agent_id)
        .and_then(|s| s.effort.clone());
    let start = FolderStart {
        project_id: &req.project_id,
        agent_id,
        cwd: path,
        branch: Some(&wt.branch),
        title: format!("Step {n} · {label}"),
        conversation,
        keep_id: keep_id.as_deref(),
        effort,
        cols: COLS,
        rows: ROWS,
    };
    let (spec, mut meta) = plan_in_folder(cfg, usage, &start)?;
    // The step card, the limits and the history see the same step as before.
    meta.kind = SessionKind::Task;
    meta.plan_id = Some(req.plan_id.clone());
    meta.step = Some(n);
    Ok((spec, meta))
}

pub fn continue_step(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    registry: &WorktreeRegistry,
    history: &History,
    req: &ContinueRequest,
) -> Result<SessionInfo, String> {
    if running_steps(sessions).contains(&(req.plan_id.clone(), req.step)) {
        return Err(format!("Step {} already has an open session", req.step));
    }
    if orchestrator_working(&sessions.list(), &req.project_id) {
        return Err(ORCHESTRATOR_WORKING.into());
    }
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == req.project_id)
        .ok_or_else(|| format!("Project not found: {}", req.project_id))?;
    let worktrees = registry.for_project(&project.id);
    let plans = list_plans(Path::new(&project.path), &cfg.agents, &worktrees);
    let step = plans
        .iter()
        .find(|p| p.id == req.plan_id)
        .and_then(|p| p.step(req.step));
    let wt = registry.find(&req.project_id, &req.plan_id, req.step);
    let records = history.log.read_since(0);
    let (spec, meta) = plan_continue(cfg, usage, req, wt.as_ref(), &records, step)?;
    // The human chose this conversation, so the parallel limit for new steps does not apply.
    sessions
        .start(spec, meta, COLS, ROWS, None)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "continue_step_tests.rs"]
mod tests;
