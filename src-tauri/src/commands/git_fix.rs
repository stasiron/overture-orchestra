//! "Fix in terminal…": an agent session in the branch's folder; the front types the prompt without Enter.

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use super::git::dir;
use crate::command::ConversationMode;
use crate::git::conflicts::ConflictState;
use crate::git::fix::{fix_dir, fix_folder_name, fix_prompt};
use crate::git::project::{check_branch, project_snapshot};
use crate::git::snapshot::SnapshotCache;
use crate::launch::session_skills::resolve_choice_by_ids;
use crate::launch::{start_in_folder, FolderStart};
use crate::pty::{now_ms, SessionInfo, SessionManager};
use crate::state::AppState;
use crate::usage::UsagePaths;
use crate::worktree::WorktreeRegistry;

#[derive(Serialize)]
pub struct FixStart {
    pub session: SessionInfo,
    pub prompt: String,
}

#[allow(clippy::too_many_arguments)]
#[tauri::command(async)]
pub fn git_fix_start(
    app: AppHandle,
    state: State<'_, AppState>,
    sessions: State<'_, SessionManager>,
    usage: State<'_, UsagePaths>,
    registry: State<'_, WorktreeRegistry>,
    cache: State<'_, SnapshotCache>,
    project_id: String,
    repo: String,
    branch: String,
    agent_id: String,
) -> Result<FixStart, String> {
    let cfg = state.snapshot()?;
    let records = registry.for_project(&project_id);
    let snap = project_snapshot(&cfg, &records, &project_id, &repo, &cache, now_ms())?;
    let b = snap
        .branches
        .iter()
        .find(|b| b.name == check_branch(&branch).unwrap_or_default())
        .ok_or_else(|| format!("Branch not found: {branch}"))?;
    let (Some(base), ConflictState::Conflicts { files }) = (&b.base, &b.conflict) else {
        return Err(format!("{branch} has no conflict with its base to fix"));
    };
    let root = match &cfg.worktree_root {
        Some(root) => root.into(),
        None => app
            .path()
            .app_local_data_dir()
            .map_err(|e| e.to_string())?
            .join("worktrees"),
    };
    let fix_root = root.join(&project_id).join("fix");
    let name = fix_folder_name(&repo, &branch);
    let cwd = fix_dir(
        &dir(&state, &project_id, &repo)?,
        &snap.worktrees,
        &branch,
        &fix_root,
        &name,
    )
    .map_err(|e| e.to_string())?;
    let home = crate::skills::home_dir();
    let skills = resolve_choice_by_ids(
        &cfg,
        home.as_deref(),
        &usage,
        &project_id,
        Some(&agent_id),
        None,
    );
    let start = FolderStart {
        project_id: &project_id,
        agent_id: Some(&agent_id),
        cwd: &cwd,
        branch: Some(&branch),
        title: format!("Fix {branch}"),
        conversation: ConversationMode::New,
        keep_id: None,
        effort: None,
        skills,
        cols: 120,
        rows: 30,
    };
    let session = start_in_folder(&cfg, &sessions, &usage, start)?;
    Ok(FixStart {
        session,
        prompt: fix_prompt(&branch, base, files),
    })
}
