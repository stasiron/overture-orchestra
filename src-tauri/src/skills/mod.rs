//! Skills the agents have on this computer (folders with a `SKILL.md`), listed for the orchestrator
//! and for Settings. 2O only reads them (and the skills CLI lock file); it never runs or changes them.

use std::path::{Path, PathBuf};

use crate::config::Provider;
use crate::plan::repos::{plan_repos, repo_dir};

pub mod effective;
pub mod inventory;
mod lock;
mod overview;
pub mod plugins;
pub mod policy;
mod scan;
pub mod step_choices;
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
    /// A plugin's skill may be named without `<plugin>:`.
    pub fn has(&self, name: &str) -> bool {
        self.skills
            .iter()
            .any(|s| inventory::same_skill(&s.name, name))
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

/// Every folder with skills of an agent program, Antigravity's plugins included; None = only the
/// user's own. Claude Code's plugins are read by `plugins::claude_plugins`.
fn session_dirs(provider: &Provider, home: Option<&Path>, project: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = match (project, home) {
        (Some(p), _) => skill_dirs(provider, home, p),
        (None, Some(h)) => user_dirs(provider, h),
        (None, None) => vec![],
    };
    if let (Provider::Antigravity, Some(h)) = (provider, home) {
        dirs.extend(plugins::antigravity_dirs(h));
    }
    dirs
}

/// Skills of Claude and Antigravity agents for a project, with those of their plugins.
pub fn catalog(home: Option<&Path>, project: &Path) -> Vec<ProviderSkills> {
    let mut groups = [Provider::Claude, Provider::Antigravity].map(|provider| ProviderSkills {
        skills: scan_dirs(&session_dirs(&provider, home, Some(project))),
        provider,
    });
    let claude = &mut groups[0].skills;
    for plugin in home.map_or(vec![], |h| plugins::claude_plugins(h, Some(project))) {
        claude.extend(plugin.skills.into_iter().map(scan::shortened));
    }
    claude.sort_by(|a, b| a.name.cmp(&b.name));
    groups.into()
}

#[cfg(test)]
#[path = "builtin_tests.rs"]
mod builtin_tests;
#[cfg(test)]
mod tests;
