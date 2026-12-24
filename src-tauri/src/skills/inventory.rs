//! Everything a rule can name: plain skills and Claude Code plugins, one entry per id.

use std::path::Path;

use serde::Serialize;

use super::plugins::{claude_plugins, modes_by_skill, modes_of};
use super::scan::{read_skills, shorten};
use super::{session_dirs, Skill};
use crate::config::Provider;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Skill,
    Plugin,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// The skill's name or `<plugin>@<marketplace>`.
    pub id: String,
    pub kind: Kind,
    pub description: String,
    pub providers: Vec<Provider>,
    /// Skills of a plugin, as `<plugin>:<skill>`.
    pub skills: Vec<String>,
    pub list_tokens: u32,
}

impl Entry {
    /// Whether a plugin brings the skill, named with or without `<plugin>:`.
    pub fn has_skill(&self, name: &str) -> bool {
        self.skills.iter().any(|s| same_skill(s, name))
    }

    /// Levels a session of `provider` can get (None = any provider). A plain skill has them only in
    /// Antigravity, where the prompt sets the level; in Claude a level needs the plugin's hooks.
    pub fn levels(&self, provider: Option<&Provider>) -> &'static [String] {
        let agy = Provider::Antigravity;
        let modes = match self.kind {
            Kind::Plugin => modes_of(&self.id),
            Kind::Skill if self.providers.contains(&agy) && provider.is_none_or(|p| *p == agy) => {
                modes_by_skill(&self.id)
            }
            Kind::Skill => None,
        };
        modes.map_or(&[], |m| &m.levels)
    }
}

/// `installed` is `name`, or `<plugin>:<name>`.
pub(super) fn same_skill(installed: &str, name: &str) -> bool {
    installed == name || installed.split_once(':').is_some_and(|(_, s)| s == name)
}

/// About how many tokens a list of names and full descriptions takes in every session.
fn list_tokens<'a>(listed: impl Iterator<Item = &'a Skill>) -> u32 {
    let chars: usize = listed
        .map(|s| s.name.chars().count() + s.description.chars().count())
        .sum();
    chars.div_ceil(4) as u32
}

/// Skills and plugins of every agent program, sorted by id; None = without a project's own ones.
pub fn inventory(home: Option<&Path>, project: Option<&Path>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for provider in [Provider::Claude, Provider::Antigravity, Provider::Codex] {
        for (_, skill) in read_skills(&session_dirs(&provider, home, project)) {
            match out.iter_mut().find(|e| e.id == skill.name) {
                Some(e) if e.providers.contains(&provider) => {}
                Some(e) => e.providers.push(provider.clone()),
                None => out.push(Entry {
                    list_tokens: list_tokens([&skill].into_iter()),
                    description: shorten(&skill.description),
                    id: skill.name,
                    kind: Kind::Skill,
                    providers: vec![provider.clone()],
                    skills: vec![],
                }),
            }
        }
    }
    for plugin in home.map_or(vec![], |h| claude_plugins(h, project)) {
        let mut providers = vec![Provider::Claude];
        // Antigravity's copy of the skill that sets the level is the same thing to the human: one row.
        let twin = modes_of(&plugin.id).and_then(|m| out.iter_mut().find(|e| e.id == m.skill));
        if let Some(twin) = twin.filter(|e| e.providers.contains(&Provider::Antigravity)) {
            twin.providers.retain(|p| *p != Provider::Antigravity);
            providers.push(Provider::Antigravity);
        }
        out.push(Entry {
            list_tokens: list_tokens(plugin.skills.iter().chain(&plugin.agents)),
            description: shorten(&plugin.description),
            id: plugin.id,
            kind: Kind::Plugin,
            providers,
            skills: plugin.skills.into_iter().map(|s| s.name).collect(),
        });
    }
    out.retain(|e| !e.providers.is_empty());
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}
