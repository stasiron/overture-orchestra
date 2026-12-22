use super::model::{AgentProfile, AppConfig, Provider};

impl AppConfig {
    pub fn provider_enabled(&self, p: &Provider) -> bool {
        !self.disabled_providers.contains(p)
    }

    /// Agents that are switched on and whose provider is not turned off in Settings.
    pub fn enabled_agents(&self) -> impl Iterator<Item = &AgentProfile> {
        self.agents
            .iter()
            .filter(|a| a.enabled && self.provider_enabled(&a.provider))
    }

    /// Why the agent cannot start at `effort` (None = its default level); None when it can.
    pub fn switched_off(&self, a: &AgentProfile, effort: Option<&str>) -> Option<String> {
        if !self.provider_enabled(&a.provider) {
            return Some(format!("Agent {} is turned off in Settings", a.id));
        }
        a.switched_off(effort)
    }

    /// The agent for a start at `effort`, or why it cannot start. Every start asks here.
    pub fn agent_to_start(&self, id: &str, effort: Option<&str>) -> Result<&AgentProfile, String> {
        let agent = self
            .agents
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| format!("Agent not found: {id}"))?;
        match self.switched_off(agent, effort) {
            Some(why) => Err(why),
            None => Ok(agent),
        }
    }
}

impl AgentProfile {
    /// The message when the model is switched off.
    pub fn model_off(&self) -> Option<String> {
        (!self.enabled).then(|| {
            format!(
                "Agent \"{}\" is turned off in Settings → Agents",
                self.label
            )
        })
    }

    /// The message when `effort` is one of the profile's levels and is switched off.
    pub fn level_off(&self, effort: &str) -> Option<String> {
        let has = |list: &[String]| list.iter().any(|e| e == effort);
        (has(&self.efforts) && has(&self.disabled_efforts)).then(|| {
            format!(
                "Level \"{effort}\" of {} is turned off in Settings → Agents",
                self.label
            )
        })
    }

    /// The model's or the level's message; the provider's switch is in `AppConfig::switched_off`.
    pub fn switched_off(&self, effort: Option<&str>) -> Option<String> {
        self.model_off()
            .or_else(|| effort.and_then(|e| self.level_off(e)))
    }

    /// Levels that are not switched off, in the profile's order.
    pub fn active_efforts(&self) -> Vec<String> {
        self.efforts
            .iter()
            .filter(|e| !self.disabled_efforts.contains(e))
            .cloned()
            .collect()
    }

    /// The default level; when it is switched off, the nearest lower one, then a higher one.
    pub fn active_default(&self) -> Option<String> {
        let default = self.default_effort.as_ref()?;
        let at = self.efforts.iter().position(|e| e == default)?;
        let (lower, higher) = self.efforts.split_at(at);
        higher
            .iter()
            .take(1)
            .chain(lower.iter().rev())
            .chain(higher.iter().skip(1))
            .find(|e| !self.disabled_efforts.contains(e))
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use crate::config::defaults::default_config;
    use crate::config::model::Provider;

    #[test]
    fn disabled_provider_hides_its_agents() {
        let mut c = default_config();
        assert!(c.provider_enabled(&Provider::Claude));
        let all = c.enabled_agents().count();
        c.disabled_providers = vec![Provider::Claude];
        assert!(!c.provider_enabled(&Provider::Claude));
        assert!(c.enabled_agents().count() < all);
        assert!(c.enabled_agents().all(|a| a.provider != Provider::Claude));
    }

    #[test]
    fn old_config_json_defaults_new_fields() {
        let mut v = serde_json::to_value(default_config()).unwrap();
        v.as_object_mut().unwrap().remove("disabledProviders");
        v["ui"].as_object_mut().unwrap().remove("restoreSessions");
        let c: crate::config::AppConfig = serde_json::from_value(v).unwrap();
        assert!(c.disabled_providers.is_empty());
        assert!(c.ui.restore_sessions);
    }

    #[test]
    fn all_providers_disabled_is_error() {
        use crate::config::validate::validate;
        let mut c = default_config();
        c.disabled_providers = vec![Provider::Claude];
        assert!(validate(&c).is_empty());
        c.disabled_providers = vec![Provider::Claude, Provider::Antigravity, Provider::Codex];
        let errs = validate(&c);
        assert!(errs.iter().any(|e| e.contains("At least one provider")));
    }

    #[test]
    fn orchestrator_with_disabled_provider_is_warning() {
        use crate::config::validate::{validate, warnings};
        let mut c = default_config();
        assert!(warnings(&c).is_empty());
        let orch = c.orchestrator.agent_id.clone();
        let provider = c
            .agents
            .iter()
            .find(|a| a.id == orch)
            .unwrap()
            .provider
            .clone();
        c.disabled_providers = vec![provider];
        assert!(validate(&c).is_empty());
        assert_eq!(warnings(&c).len(), 1);
    }
}
