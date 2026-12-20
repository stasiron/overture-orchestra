//! Config version 2: agent profiles with a model and reasoning levels.

use super::defaults::{default_agents, CONFIG_VERSION};
use super::migrate_agents_v3::{add_new_profiles, fill_use_for};
use super::AppConfig;

/// Old default ids whose level was part of the name.
const RENAMES: [(&str, &str); 2] = [
    ("claude-opus-high", "claude-opus"),
    ("gemini", "gemini-neon"),
];

/// Runs once per config version: version 1 gets the whole catalog (`upgrade_v1`), version 2 only
/// the profiles added since (`add_new_profiles`); both get catalog "use for" texts where empty.
pub fn migrate_agents(cfg: &mut AppConfig) -> bool {
    if cfg.version >= CONFIG_VERSION {
        return false;
    }
    if cfg.version < 2 {
        upgrade_v1(cfg);
    } else {
        add_new_profiles(cfg);
    }
    fill_use_for(cfg);
    cfg.version = CONFIG_VERSION;
    true
}

/// Renames old default profiles, replaces default profiles without levels by the catalog ones
/// (keeping their color) and adds catalog profiles that are missing.
fn upgrade_v1(cfg: &mut AppConfig) {
    for (old, new) in RENAMES {
        if cfg.agents.iter().any(|a| a.id == new) {
            continue;
        }
        if let Some(a) = cfg.agents.iter_mut().find(|a| a.id == old) {
            a.id = new.into();
        }
        if cfg.orchestrator.agent_id == old {
            cfg.orchestrator.agent_id = new.into();
            if old == "claude-opus-high" && cfg.orchestrator.effort.is_none() {
                cfg.orchestrator.effort = Some("high".into());
            }
        }
    }
    for c in default_agents() {
        match cfg.agents.iter_mut().find(|a| a.id == c.id) {
            Some(a) if a.efforts.is_empty() => {
                let color = std::mem::take(&mut a.color);
                *a = c;
                a.color = color;
            }
            Some(_) => {}
            None => cfg.agents.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_config;
    use crate::config::validate::validate;
    use crate::config::{AgentProfile, Provider};

    /// A config as stage 1c saved it (version 1, three profiles, one of them custom-colored).
    fn v1() -> AppConfig {
        let mut c = default_config();
        c.version = 1;
        let old = |id: &str, args: &[&str], color: &str| AgentProfile {
            id: id.into(),
            label: id.into(),
            provider: Provider::Claude,
            command: "claude".into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            color: color.into(),
            ..Default::default()
        };
        c.agents = vec![
            old(
                "claude-sonnet",
                &["--model", "sonnet", "{prompt}"],
                "#111111",
            ),
            old(
                "claude-opus-high",
                &["--model", "opus", "{prompt}"],
                "#B4532A",
            ),
            old("gemini", &["-i", "{prompt}"], "#4285F4"),
            old("my-agent", &["{prompt}"], "#222222"),
        ];
        c.orchestrator.agent_id = "claude-opus-high".into();
        c.orchestrator.effort = None;
        c
    }

    #[test]
    fn upgrades_old_profiles_once() {
        let mut c = v1();
        assert!(migrate_agents(&mut c));
        let ids: Vec<_> = c.agents.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "claude-sonnet",
                "claude-opus",
                "gemini-neon",
                "my-agent",
                "gemini-carbon",
                "gemini-helium",
                "gemini-hydrogen"
            ]
        );
        assert_eq!(c.agents[0].color, "#111111");
        assert_eq!(c.agents[0].model.as_deref(), Some("sonnet"));
        assert_eq!(c.agents[2].args[1], "{model}-{effort}");
        assert_eq!(c.agents[3].args, ["{prompt}"]);
        assert_eq!(c.orchestrator.agent_id, "claude-opus");
        assert_eq!(c.orchestrator.effort.as_deref(), Some("high"));
        assert!(validate(&c).is_empty(), "{:?}", validate(&c));
        c.agents.retain(|a| a.id != "gemini-carbon");
        assert!(!migrate_agents(&mut c));
        assert_eq!(c.agents.len(), 6);
    }
}
