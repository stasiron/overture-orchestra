//! Deployments tab commands. They call git and gh, so they run off the UI thread (`async`).

use tauri::State;

use crate::deploy::load::{project_overview, DeployCache};
use crate::deploy::DeployOverview;
use crate::pty::now_ms;
use crate::state::AppState;

/// Environments, releases, tags and plan notes; cached for a minute unless `force`.
#[tauri::command(async)]
pub fn deploy_overview(
    state: State<'_, AppState>,
    cache: State<'_, DeployCache>,
    project_id: String,
    repo: String,
    force: bool,
) -> Result<DeployOverview, String> {
    project_overview(
        &state.snapshot()?,
        &project_id,
        &repo,
        &cache,
        force,
        now_ms(),
    )
}
