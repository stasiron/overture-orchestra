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
}

impl AgentProfile {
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
