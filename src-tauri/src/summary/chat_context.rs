//! What a chat's topic gives the model to read: the project (branches, commits, plans), one commit or
//! merge, or a terminal's text.

use std::path::Path;

use super::chat::{ChatRequest, ChatTopic};
use super::commit::{bullets, commit_material};
use super::input::truncate_chars;
use super::terminal::{clean_terminal, clean_title};
use crate::config::AppConfig;
use crate::git::commit_changes::commit_changes;
use crate::git::graph::graph_log;
use crate::git::project::{find_project, project_snapshot, repo_path};
use crate::git::snapshot::{BranchInfo, SnapshotCache};
use crate::plan::{list_plans, Plan, PlanStep};
use crate::worktree::WorktreeRecord;

pub const MAX_MATERIAL: usize = 3500;
const COMMITS: usize = 15;
const MAX_COMMITS_CHARS: usize = 1100;
const MAX_PLANS_CHARS: usize = 1100;
/// For a section's title and its "… and N more" line.
const SECTION: usize = 60;

/// Where the material comes from; `records` are the project's step worktrees.
pub struct Sources<'a> {
    pub cfg: &'a AppConfig,
    pub records: &'a [WorktreeRecord],
    pub cache: &'a SnapshotCache,
    pub now_ms: u64,
}

fn ago(now_ms: u64, then_ms: u64) -> String {
    let minutes = now_ms.saturating_sub(then_ms) / 60_000;
    match minutes {
        0..60 => format!("{minutes} min ago"),
        60..2880 => format!("{} h ago", minutes / 60),
        _ => format!("{} days ago", minutes / 1440),
    }
}

fn branch_line(b: &BranchInfo) -> String {
    let mut line = b.name.clone();
    if b.is_current {
        line.push_str(" (current)");
    }
    if let Some(base) = &b.base {
        let merged = if b.merged_into_base { "" } else { "not " };
        line.push_str(&format!(
            ": {merged}merged into {base}, {} ahead, {} behind",
            b.ahead_base, b.behind_base
        ));
    }
    if b.uncommitted > 0 {
        line.push_str(&format!(", {} unsaved files", b.uncommitted));
    }
    line
}

fn step_state(plan: &Plan, step: &PlanStep) -> &'static str {
    let waits = |id: &u32| plan.step(*id).is_some_and(|s| !s.done);
    if step.done {
        "done"
    } else if step.done_in_branch {
        "done, not merged yet"
    } else if step.depends_on.iter().any(waits) {
        "waits for other steps"
    } else {
        "not done"
    }
}

/// One line for the plan and one for each step that is left.
fn plan_lines(plan: &Plan) -> Vec<String> {
    let done = plan.steps.iter().filter(|s| s.done).count();
    let (title, all) = (&plan.title, plan.steps.len());
    let head = format!("Plan \"{title}\" ({}): {done} of {all} done", plan.status);
    let left = plan.steps.iter().filter(|s| !s.done);
    let steps = left.map(|s| format!("step {} \"{}\": {}", s.id, s.title, step_state(plan, s)));
    std::iter::once(head).chain(steps).collect()
}

/// Commits and plans get their share; branches get the rest.
pub(super) fn project_text(
    head: &str,
    branches: &[String],
    commits: &[String],
    plans: &[String],
) -> String {
    let commits = bullets(commits, MAX_COMMITS_CHARS);
    let plans = bullets(plans, MAX_PLANS_CHARS);
    let used = [head, &commits, &plans].map(|s| s.chars().count());
    let room = MAX_MATERIAL.saturating_sub(used.iter().sum::<usize>() + 3 * SECTION);
    let branches = bullets(branches, room);
    format!(
        "{head}\nBranches:\n{branches}\nLatest commits (newest first):\n{commits}\nPlans:\n{plans}"
    )
}

/// The current branch comes first, merged ones last.
fn project_material(src: &Sources, req: &ChatRequest) -> Result<String, String> {
    let project = find_project(src.cfg, &req.project_id)?;
    let (id, repo, now) = (&req.project_id, &req.repo, src.now_ms);
    let mut snap = project_snapshot(src.cfg, src.records, id, repo, src.cache, now)?;
    let mut commits = graph_log(&repo_path(project, repo)?, false).map_err(|e| e.to_string())?;
    commits.sort_by_key(|c| std::cmp::Reverse(c.time_ms));
    let commits: Vec<String> = commits
        .iter()
        .take(COMMITS)
        .map(|c| format!("{} ({}, {})", c.subject, c.author, ago(now, c.time_ms)))
        .collect();
    let plans = list_plans(Path::new(&project.path), &src.cfg.agents, src.records);
    let plans: Vec<String> = plans.iter().flat_map(plan_lines).collect();
    snap.branches
        .sort_by_key(|b| (!b.is_current, b.merged_into_base));
    let branches: Vec<String> = snap.branches.iter().map(branch_line).collect();

    let unsaved = if snap.dirty { "yes" } else { "no" };
    let head = format!(
        "Project: {}\nMain branch: {}\nUnsaved changes in the project folder: {unsaved}\n",
        truncate_chars(&project.name, 80),
        snap.default_branch
    );
    Ok(project_text(&head, &branches, &commits, &plans))
}

/// At most `MAX_MATERIAL` characters.
pub fn material(src: &Sources, req: &ChatRequest) -> Result<String, String> {
    let text = match &req.topic {
        ChatTopic::Project => project_material(src, req)?,
        ChatTopic::Commit { hash } => {
            let dir = repo_path(find_project(src.cfg, &req.project_id)?, &req.repo)?;
            let changes = commit_changes(&dir, hash).map_err(|e| e.to_string())?;
            let what = if changes.is_merge { "merge" } else { "commit" };
            let head = format!("One git {what}.\n");
            let room = MAX_MATERIAL - head.chars().count();
            head + &commit_material(&changes, room)
        }
        ChatTopic::Terminal { title, text } => {
            let head = format!("The end of a terminal's text: {}\n", clean_title(title));
            let room = MAX_MATERIAL - head.chars().count();
            head + &clean_terminal(text, room)
        }
    };
    Ok(truncate_chars(&text, MAX_MATERIAL))
}
