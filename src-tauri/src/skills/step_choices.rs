//! Skills the human chose for plan steps on the board; kept in `<app_local_data_dir>/step-skills.json`,
//! never in a repository.

use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::config::SkillChoice;

pub const FILE: &str = "step-skills.json";

/// Serializes read-modify-write cycles of the file.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StepSkills {
    pub project_id: String,
    pub plan_id: String,
    pub step: u32,
    #[serde(flatten)]
    pub choice: SkillChoice,
}

#[derive(Debug, Error)]
pub enum StepSkillsError {
    #[error("cannot write step skills: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot serialize step skills: {0}")]
    Json(#[from] serde_json::Error),
    #[error("step skills lock poisoned")]
    Lock,
    #[error("{0}")]
    Invalid(String),
}

/// Missing or corrupted file = no choices.
fn read_all(path: &Path) -> Vec<StepSkills> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// The choices for the steps of a project.
pub fn list(path: &Path, project_id: &str) -> Vec<StepSkills> {
    let mut all = read_all(path);
    all.retain(|s| s.project_id == project_id);
    all
}

pub fn find(path: &Path, project_id: &str, plan_id: &str, step: u32) -> Option<SkillChoice> {
    let mut all = list(path, project_id).into_iter();
    all.find(|s| s.plan_id == plan_id && s.step == step)
        .map(|s| s.choice)
}

/// Gives every one of `steps` the same choice; None or an empty choice = as in the plan again
/// (atomic write).
pub fn save(
    path: &Path,
    project_id: &str,
    plan_id: &str,
    steps: &[u32],
    choice: Option<SkillChoice>,
) -> Result<(), StepSkillsError> {
    let choice = choice.filter(|c| !c.is_empty());
    let errors = choice.as_ref().map(SkillChoice::errors).unwrap_or_default();
    if !errors.is_empty() {
        return Err(StepSkillsError::Invalid(errors.join("; ")));
    }
    let _guard = WRITE_LOCK.lock().map_err(|_| StepSkillsError::Lock)?;
    let mut all = read_all(path);
    all.retain(|s| s.project_id != project_id || s.plan_id != plan_id || !steps.contains(&s.step));
    if let Some(choice) = choice {
        all.extend(steps.iter().map(|step| StepSkills {
            project_id: project_id.into(),
            plan_id: plan_id.into(),
            step: *step,
            choice: choice.clone(),
        }));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&all)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
#[path = "step_choices_tests.rs"]
mod tests;
