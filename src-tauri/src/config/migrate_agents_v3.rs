//! Config version 3: the Gemini Helium profile and "use for" texts of the catalog profiles.

use super::defaults::default_agents;
use super::AppConfig;

/// Catalog profiles added in config version 3.
const ADDED_IN_V3: [&str; 1] = ["gemini-helium"];

/// Adds the profiles new in version 3 that the config lacks; profiles the user removed earlier stay removed.
pub fn add_new_profiles(cfg: &mut AppConfig) {
    for c in default_agents() {
        if ADDED_IN_V3.contains(&c.id.as_str()) && !cfg.agents.iter().any(|a| a.id == c.id) {
            cfg.agents.push(c);
        }
    }
}

/// Gives catalog profiles the catalog "use for" text where the user left it empty.
pub fn fill_use_for(cfg: &mut AppConfig) {
    for c in default_agents() {
        if let Some(a) = cfg.agents.iter_mut().find(|a| a.id == c.id) {
            if a.use_for.trim().is_empty() {
                a.use_for = c.use_for;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::defaults::default_config;
    use crate::config::migrate_agents::migrate_agents;
    use crate::config::validate::validate;

    #[test]
    fn version_2_gets_helium_and_empty_use_for_only() {
        let mut c = default_config();
        c.version = 2;
        c.agents
            .retain(|a| a.id != "gemini-helium" && a.id != "gemini-carbon");
        for a in c.agents.iter_mut() {
            if a.id.starts_with("gemini") {
                a.use_for.clear();
            }
        }
        c.agents[0].use_for = "my own words".into();
        assert!(migrate_agents(&mut c));
        let ids: Vec<_> = c.agents.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "claude-sonnet",
                "claude-opus",
                "gemini-neon",
                "gemini-hydrogen",
                "gemini-helium"
            ]
        );
        assert_eq!(c.agents[0].use_for, "my own words");
        assert!(c.agents[2].use_for.contains("race-condition"));
        assert!(c.agents[3].use_for.contains("Helium"));
        let helium = &c.agents[4];
        assert_eq!(helium.model.as_deref(), Some("gemini-helium"));
        assert_eq!(helium.default_effort.as_deref(), Some("high"));
        assert_eq!(helium.efforts, ["low", "medium", "high", "xhigh"]);
        assert!(validate(&c).is_empty(), "{:?}", validate(&c));
        assert!(!migrate_agents(&mut c));
    }
}
