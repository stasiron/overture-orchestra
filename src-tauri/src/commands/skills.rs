//! The user's skills, for Settings → Skills.

use crate::skills::{home_dir, overview, SkillInfo};

/// Reads many folders, so it is async (off the UI thread).
#[tauri::command(async)]
pub fn skills_overview() -> Vec<SkillInfo> {
    home_dir().map(|h| overview(&h)).unwrap_or_default()
}
