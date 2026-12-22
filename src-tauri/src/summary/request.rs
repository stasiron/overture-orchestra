//! What the UI asks for: one branch head or commit of a project's repository. Git is read only when a summary
//! will really be made (summaries on, none yet or "Summarize again").

use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;

use super::commit::build_commit_prompt;
use super::input::{build_prompt, collect};
use super::job::Job;
use super::queue::SummaryQueue;
use super::SummaryView;
use crate::config::local_model::LocalModelConfig;
use crate::git::commit_changes::{check_hash, commit_changes};

#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryRequest {
    pub project_id: String,
    /// "" = the project folder, else the submodule path (as in the Git tab).
    pub repo: String,
    pub branch: String,
    /// The branch's base (e.g. the plan's target branch); commits are `base..branch`.
    pub base: String,
    pub head_sha: String,
    pub step_title: String,
    pub step_task: String,
    pub plan_id: Option<String>,
    pub step: Option<u32>,
}

/// One commit or merge, always asked for with a click.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CommitSummaryRequest {
    pub project_id: String,
    pub repo: String,
    /// The full hash.
    pub hash: String,
}

/// One summary to look up (`summary_get`); `branch` "" = the commit `head_sha`.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SummaryKey {
    pub project_id: String,
    pub repo: String,
    pub branch: String,
    pub head_sha: String,
}

/// Queues a summary of `req` (repository folder `dir`); `force` = "Summarize again".
pub fn request(
    queue: &Arc<SummaryQueue>,
    cfg: &LocalModelConfig,
    dir: &Path,
    req: &SummaryRequest,
    force: bool,
) -> Result<SummaryView, String> {
    let mut job = Job {
        project_id: req.project_id.clone(),
        plan_id: req.plan_id.clone(),
        step: req.step,
        repo: dir.to_string_lossy().into(),
        branch: req.branch.clone(),
        head_sha: req.head_sha.clone(),
        ..Default::default()
    };
    if let Some(now) = queue.settled(&job, cfg, force) {
        return Ok(now);
    }
    let input = collect(dir, &req.base, &req.branch, &req.step_title, &req.step_task)
        .map_err(|e| e.to_string())?;
    job.prompt = build_prompt(&input, &cfg.language);
    Ok(queue.request(job, cfg, force))
}

/// Queues a summary of one commit or merge before the automatic ones.
pub fn request_commit(
    queue: &Arc<SummaryQueue>,
    cfg: &LocalModelConfig,
    dir: &Path,
    req: &CommitSummaryRequest,
    force: bool,
) -> Result<SummaryView, String> {
    let hash = check_hash(&req.hash).map_err(|e| e.to_string())?;
    let mut job = Job {
        project_id: req.project_id.clone(),
        repo: dir.to_string_lossy().into(),
        head_sha: hash.into(),
        clicked: true,
        ..Default::default()
    };
    if let Some(now) = queue.settled(&job, cfg, force) {
        return Ok(now);
    }
    let changes = commit_changes(dir, hash).map_err(|e| e.to_string())?;
    job.prompt = build_commit_prompt(&changes, &cfg.language);
    Ok(queue.request(job, cfg, force))
}

#[cfg(test)]
#[path = "request_tests.rs"]
mod tests;
