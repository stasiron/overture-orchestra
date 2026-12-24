//! The user's skills: what is installed, what a session gets, and choices for plan steps.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};

use crate::config::SkillChoice;
use crate::skills::effective::{effective_for, EffectiveSkill, SkillScope};
use crate::skills::step_choices::{self, StepSkills};
use crate::skills::{home_dir, overview, SkillInfo};
use crate::state::AppState;

fn choices_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    Ok(dir.join(step_choices::FILE))
}

/// Reads many folders, so it is async (off the UI thread).
#[tauri::command(async)]
pub fn skills_overview() -> Vec<SkillInfo> {
    home_dir().map(|h| overview(&h)).unwrap_or_default()
}

/// Skills and plugins with the state and level a session of `scope` gets, and where they come from.
#[tauri::command(async)]
pub fn skills_effective(
    app: AppHandle,
    state: State<'_, AppState>,
    scope: SkillScope,
) -> Result<Vec<EffectiveSkill>, String> {
    let choices = choices_file(&app)?;
    effective_for(&state.snapshot()?, home_dir().as_deref(), &choices, &scope)
}

#[tauri::command(async)]
pub fn step_skills_list(app: AppHandle, project_id: String) -> Result<Vec<StepSkills>, String> {
    Ok(step_choices::list(&choices_file(&app)?, &project_id))
}

/// `choice` = None: the steps go back to the plan and the rules.
#[tauri::command(async)]
pub fn step_skills_save(
    app: AppHandle,
    project_id: String,
    plan_id: String,
    steps: Vec<u32>,
    choice: Option<SkillChoice>,
) -> Result<(), String> {
    step_choices::save(&choices_file(&app)?, &project_id, &plan_id, &steps, choice)
        .map_err(|e| e.to_string())
}
