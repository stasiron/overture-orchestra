//! Skills the agents have on this computer (folders with a `SKILL.md`), listed for the orchestrator
//! and for Settings. 2O only reads them (and the skills CLI lock file); it never runs or changes them.

use std::path::{Path, PathBuf};

use crate::config::Provider;
use crate::plan::repos::{plan_repos, repo_dir};

mod lock;
mod overview;
mod scan;
pub use overview::{overview, SkillInfo};
pub use scan::{parse_skill, scan_dirs};

#[derive(Debug, Clone, PartialEq)]
pub struct Skill {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProviderSkills {
    pub provider: Provider,
    pub skills: Vec<Skill>,
}

impl ProviderSkills {
    pub fn has(&self, name: &str) -> bool {
        self.skills.iter().any(|s| s.name == name)
    }
}

/// The user's home folder (`USERPROFILE` on Windows).
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

/// Skill folders under the home folder and under a repository, the winning one first.
fn folders(provider: &Provider) -> (&'static [&'static str], &'static [&'static str]) {
    match provider {
        Provider::Claude => (&[".claude/skills"], &[".claude/skills"]),
        Provider::Antigravity => (
            &[
                ".gemini/config/skills",
                ".agents/skills",
                ".gemini/antigravity-cli/skills",
                ".gemini/skills",
                ".gemini/antigravity/skills",
            ],
            &[".agents/skills", ".agent/skills", ".gemini/skills"],
        ),
        Provider::Codex => (&[".agents/skills"], &[".agents/skills"]),
        Provider::Custom => (&[], &[]),
    }
}

/// The user-level skill folders of an agent program.
pub fn user_dirs(provider: &Provider, home: &Path) -> Vec<PathBuf> {
    folders(provider).0.iter().map(|d| home.join(d)).collect()
}

/// Where each agent program keeps skills: user folders, then each repository of the project.
pub fn skill_dirs(provider: &Provider, home: Option<&Path>, project: &Path) -> Vec<PathBuf> {
    let mut dirs = home.map(|h| user_dirs(provider, h)).unwrap_or_default();
    for r in plan_repos(project) {
        let root = repo_dir(project, &r);
        dirs.extend(folders(provider).1.iter().map(|d| root.join(d)));
    }
    dirs
}

/// Skills of Claude and Antigravity agents for a project.
pub fn catalog(home: Option<&Path>, project: &Path) -> Vec<ProviderSkills> {
    [Provider::Claude, Provider::Antigravity]
        .into_iter()
        .map(|provider| ProviderSkills {
            skills: scan_dirs(&skill_dirs(&provider, home, project)),
            provider,
        })
        .collect()
}

#[cfg(test)]
mod tests;
