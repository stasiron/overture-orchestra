//! The user's own skills for Settings: one entry per name, with the providers that see it.

use std::path::Path;

use serde::Serialize;

use super::scan::{read_skills, shorten};
use super::{lock, user_dirs};
use crate::config::Provider;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    pub source: Option<String>,
    pub providers: Vec<Provider>,
    /// Installed by the skills CLI, so it can update and remove it.
    pub managed: bool,
    pub path: String,
}

/// Where the skills CLI keeps the real folder; the agents' own folders may only link to it.
const SHARED_DIR: &str = ".agents/skills";

/// User-level skills of every provider, sorted by name.
pub fn overview(home: &Path) -> Vec<SkillInfo> {
    let sources = lock::read_sources(home);
    let shared = home.join(SHARED_DIR);
    let mut out: Vec<SkillInfo> = Vec::new();
    for provider in [Provider::Claude, Provider::Antigravity, Provider::Codex] {
        for (dir, skill) in read_skills(&user_dirs(&provider, home)) {
            let folder = dir.file_name().map(|f| f.to_string_lossy().into_owned());
            let entry = sources
                .get(&skill.name)
                .or_else(|| sources.get(&folder.unwrap_or_default()));
            // Component by component, so Windows gets one kind of separator.
            let path = dir.components().collect::<std::path::PathBuf>();
            let path = path.to_string_lossy().into_owned();
            match out.iter_mut().find(|s| s.name == skill.name) {
                Some(known) => {
                    if !known.providers.contains(&provider) {
                        known.providers.push(provider.clone());
                    }
                    if dir.parent() == Some(shared.as_path()) {
                        known.path = path;
                    }
                }
                None => out.push(SkillInfo {
                    name: skill.name,
                    description: shorten(&skill.description),
                    source: entry.cloned().flatten(),
                    providers: vec![provider.clone()],
                    managed: entry.is_some(),
                    path,
                }),
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}
