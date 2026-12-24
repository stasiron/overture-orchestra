//! Plugins of Claude Code and Antigravity installed here, and what 2O knows about some of them
//! (`resources/agent-plugins.json`). Read only.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::scan::{parse_skill, read_skills};
use super::Skill;
use crate::config::SkillState;
use crate::state::same_path;

/// A plugin that works in the whole session, at a level taken from an environment variable.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct PluginModes {
    pub env: String,
    pub levels: Vec<String>,
    pub default: String,
    /// The skill that sets the level where the variable has no effect (Antigravity).
    pub skill: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Known {
    id: String,
    skill: Option<String>,
    default_state: Option<SkillState>,
    modes: Option<PluginModes>,
}

/// Empty if the file is broken (a test keeps it valid).
static KNOWN: LazyLock<Vec<Known>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../resources/agent-plugins.json")).unwrap_or_default()
});

/// `<plugin>@<marketplace>` → `<plugin>`.
pub fn plugin_name(id: &str) -> &str {
    id.split('@').next().unwrap_or(id)
}

fn known(id: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|p| p.id == plugin_name(id))
}

/// Levels of a plugin, by its id with or without `@<marketplace>`.
pub fn modes_of(id: &str) -> Option<&'static PluginModes> {
    known(id)?.modes.as_ref()
}

/// Built-in default state of a plugin (with or without `@<marketplace>`).
pub fn default_state_of(id: &str) -> Option<SkillState> {
    known(id)?.default_state
}

/// Main skill name of a known plugin (with or without `@<marketplace>`).
pub fn skill_of(id: &str) -> Option<&'static str> {
    known(id)?.skill.as_deref()
}

/// Levels that belong to a plain skill, e.g. Antigravity's copy of `ponytail`.
pub(super) fn modes_by_skill(name: &str) -> Option<&'static PluginModes> {
    let mut all = KNOWN.iter().filter_map(|p| p.modes.as_ref());
    all.find(|m| m.skill == name)
}

/// `plugins` of Claude Code's own list: `<plugin>@<marketplace>` → its installations.
pub fn read_installed(home: &Path) -> Map<String, Value> {
    let text = std::fs::read_to_string(home.join(".claude/plugins/installed_plugins.json"));
    let json = text.ok().and_then(|t| serde_json::from_str(&t).ok());
    match json {
        Some(Value::Object(mut v)) => match v.remove("plugins") {
            Some(Value::Object(plugins)) => plugins,
            _ => Map::new(),
        },
        _ => Map::new(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ClaudePlugin {
    pub id: String,
    pub description: String,
    /// `<plugin>:<skill>`, full descriptions.
    pub skills: Vec<Skill>,
    /// Subagents, which Claude also lists in every session.
    pub agents: Vec<Skill>,
}

fn subagents(dir: &Path) -> Vec<Skill> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let files = entries
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"));
    files
        .filter_map(|p| {
            let text = std::fs::read_to_string(&p).ok()?;
            Some(parse_skill(&text, &p.file_stem()?.to_string_lossy()))
        })
        .collect()
}

fn read_plugin(id: &str, dir: &Path) -> ClaudePlugin {
    let named = |skill: Skill| Skill {
        name: format!("{}:{}", plugin_name(id), skill.name),
        ..skill
    };
    let about = std::fs::read_to_string(dir.join(".claude-plugin/plugin.json")).ok();
    let about = about.and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let skills = read_skills(&[dir.join("skills")]);
    ClaudePlugin {
        id: id.to_string(),
        description: about
            .and_then(|v| v["description"].as_str().map(String::from))
            .unwrap_or_default(),
        skills: skills.into_iter().map(|(_, s)| named(s)).collect(),
        agents: subagents(&dir.join("agents"))
            .into_iter()
            .map(named)
            .collect(),
    }
}

/// Claude Code's plugins for `project`; None = only those installed for every project.
pub(super) fn claude_plugins(home: &Path, project: Option<&Path>) -> Vec<ClaudePlugin> {
    let here = |install: &&Value| match install["projectPath"].as_str() {
        Some(path) => project.is_some_and(|p| same_path(path, &p.to_string_lossy())),
        None => true,
    };
    read_installed(home)
        .iter()
        .filter_map(|(id, installs)| {
            let install = installs.as_array()?.iter().find(here)?;
            let dir = install["installPath"].as_str()?;
            Some(read_plugin(id, Path::new(dir)))
        })
        .collect()
}

/// Skill folders of Antigravity's plugins.
pub(super) fn antigravity_dirs(home: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(home.join(".gemini/config/plugins"));
    let entries = entries.into_iter().flatten().flatten();
    let mut dirs: Vec<PathBuf> = entries.map(|e| e.path().join("skills")).collect();
    dirs.sort();
    dirs
}
