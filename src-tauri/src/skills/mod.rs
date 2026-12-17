//! Skills the agents have on this computer (folders with a `SKILL.md`), listed for the orchestrator.
//! 2O only reads each skill's name and description; it never runs or changes them.

use std::path::{Path, PathBuf};

use crate::config::Provider;
use crate::plan::repos::{plan_repos, repo_dir};

mod scan;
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

/// Where each agent program keeps skills: user folders, then each repository of the project.
pub fn skill_dirs(provider: &Provider, home: Option<&Path>, project: &Path) -> Vec<PathBuf> {
    let (user, repo): (&[&str], &[&str]) = match provider {
        Provider::Claude => (&[".claude/skills"], &[".claude/skills"]),
        Provider::Antigravity => (
            &[
                ".gemini/config/skills",
                ".gemini/skills",
                ".gemini/antigravity/skills",
            ],
            &[".agent/skills", ".gemini/skills"],
        ),
        Provider::Codex | Provider::Custom => (&[], &[]),
    };
    let mut dirs: Vec<PathBuf> = home
        .map(|h| user.iter().map(|d| h.join(d)).collect())
        .unwrap_or_default();
    for r in plan_repos(project) {
        dirs.extend(repo.iter().map(|d| repo_dir(project, &r).join(d)));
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
