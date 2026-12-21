//! What the UI asks for: one branch head of a project's repository. Git is read only when a summary
//! will really be made (summaries on, none yet or "Summarize again").

use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;

use super::input::{build_prompt, collect};
use super::job::Job;
use super::queue::{is_on, SummaryQueue};
use super::{SummaryState, SummaryView};
use crate::config::local_model::LocalModelConfig;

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

/// One branch head to look up (`summary_get`).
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
    let repo = dir.to_string_lossy().to_string();
    let now = queue.view(&repo, &req.branch, &req.head_sha);
    let has = !force && now.state != SummaryState::None;
    if !is_on(cfg) || has || now.state == SummaryState::Pending {
        return Ok(now);
    }
    let input = collect(dir, &req.base, &req.branch, &req.step_title, &req.step_task)
        .map_err(|e| e.to_string())?;
    let job = Job {
        project_id: req.project_id.clone(),
        plan_id: req.plan_id.clone(),
        step: req.step,
        repo,
        branch: req.branch.clone(),
        head_sha: req.head_sha.clone(),
        prompt: build_prompt(&input, &cfg.language),
        ..Default::default()
    };
    Ok(queue.request(job, cfg, force))
}

#[cfg(test)]
#[path = "request_tests.rs"]
mod tests;
