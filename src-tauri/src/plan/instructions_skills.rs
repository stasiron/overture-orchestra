//! Formatting `{skills}` for orchestrator instructions: skip skills turned off for every
//! enabled agent of a provider, shorten descriptions on a word boundary, and show fixed modes.

use super::instructions::shorten_desc;
use crate::config::{AgentProfile, Provider, SkillChoice, SkillRule, SkillState};
use crate::skills::inventory::Entry;
use crate::skills::plugins::{modes_of, plugin_name, skill_of};
use crate::skills::policy::{builtin_choice, resolve, rule_layers, Source};
use crate::skills::ProviderSkills;

/// Inputs needed to apply `skills::policy::resolve` while rendering `{skills}`.
#[derive(Clone, Copy)]
pub struct SkillsPolicy<'a> {
    pub entries: &'a [Entry],
    pub rules: &'a [SkillRule],
    pub project_id: Option<&'a str>,
}

struct Ctx<'a> {
    policy: SkillsPolicy<'a>,
    builtin: SkillChoice,
    provider: &'a Provider,
    agents: &'a [&'a AgentProfile],
}

impl Ctx<'_> {
    fn resolve(&self, entry: &Entry, agent: &AgentProfile) -> (Option<SkillState>, Option<String>) {
        let mut layers = vec![(Source::Default, self.builtin.clone())];
        layers.extend(rule_layers(
            self.policy.rules,
            self.policy.project_id,
            Some(&agent.id),
        ));
        let r = resolve(&entry.id, entry.levels(Some(self.provider)), &layers);
        (r.state, r.level)
    }

    fn off_for_all(&self, entry: &Entry) -> bool {
        self.agents
            .iter()
            .all(|a| self.resolve(entry, a).0 == Some(SkillState::Off))
    }

    fn find(&self, name: &str) -> Option<&Entry> {
        let has = |e: &&Entry| e.providers.contains(self.provider);
        self.policy
            .entries
            .iter()
            .filter(has)
            .find(|e| e.id == name)
            .or_else(|| {
                self.policy
                    .entries
                    .iter()
                    .filter(has)
                    .find(|e| e.has_skill(name) || skill_of(&e.id) == Some(name))
            })
    }

    fn mode_for(&self, entry: &Entry, agent: &AgentProfile, default: Option<&str>) -> String {
        match self.resolve(entry, agent) {
            (Some(SkillState::Off), _) => "off".into(),
            (_, Some(l)) => l,
            _ => default.unwrap_or_default().into(),
        }
    }

    fn modes_line(&self) -> Option<String> {
        let mut parts = Vec::new();
        for entry in self.policy.entries {
            let levels = entry.levels(Some(self.provider));
            if !entry.providers.contains(self.provider)
                || levels.is_empty()
                || self.off_for_all(entry)
            {
                continue;
            }
            let def = modes_of(&entry.id).map(|m| m.default.as_str());
            let vals: Vec<_> = self
                .agents
                .iter()
                .map(|a| (a.id.as_str(), self.mode_for(entry, a, def)))
                .collect();
            let now = if vals.iter().all(|(_, l)| *l == vals[0].1) {
                vals[0].1.clone()
            } else {
                let p: Vec<_> = vals.iter().map(|(i, l)| format!("`{i}`: {l}")).collect();
                p.join(", ")
            };
            let (name, lv) = (plugin_name(&entry.id), levels.join(", "));
            parts.push(format!("`{name}` ({lv}; teraz {now})"));
        }
        (!parts.is_empty()).then(|| format!("   tryby stałe: {}", parts.join(", ")))
    }
}

/// Skills per provider that has agents, applying `policy` when given.
pub fn skills_list_with(
    skills: &[ProviderSkills],
    agents: &[AgentProfile],
    policy: Option<&SkillsPolicy>,
) -> String {
    let builtin = policy.map(|p| builtin_choice(p.entries));
    let mut out = Vec::new();
    for group in skills {
        let prov_agents: Vec<&AgentProfile> = agents
            .iter()
            .filter(|a| a.provider == group.provider)
            .collect();
        if prov_agents.is_empty() {
            continue;
        }
        let pname = match group.provider {
            Provider::Claude => "Claude",
            Provider::Antigravity => "Antigravity",
            Provider::Codex => "Codex",
            Provider::Custom => "Other",
        };
        let ids: Vec<_> = prov_agents.iter().map(|a| format!("`{}`", a.id)).collect();
        out.push(format!("   {pname} (agenci {}):", ids.join(", ")));
        let ctx = policy.zip(builtin.as_ref()).map(|(p, b)| Ctx {
            policy: *p,
            builtin: b.clone(),
            provider: &group.provider,
            agents: &prov_agents,
        });
        out.extend(ctx.as_ref().and_then(Ctx::modes_line));
        let visible: Vec<_> = group
            .skills
            .iter()
            .filter(|s| {
                ctx.as_ref()
                    .and_then(|c| c.find(&s.name).map(|e| !c.off_for_all(e)))
                    .unwrap_or(true)
            })
            .collect();
        if visible.is_empty() {
            out.push("   - (brak skilli)".into());
        }
        for s in visible {
            match shorten_desc(&s.description).as_str() {
                "" => out.push(format!("   - `{}`", s.name)),
                d => out.push(format!("   - `{}` — {d}", s.name)),
            }
        }
    }
    out.join("\n")
}
