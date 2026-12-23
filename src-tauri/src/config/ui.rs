use serde::{Deserialize, Serialize};

pub const GIT_MINI_VIEWS: [&str; 2] = ["graph", "tree"];
pub const CHECKS_ORDERS: [&str; 2] = ["newest", "oldest"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiConfig {
    pub close_to_tray: bool,
    /// Offer to reopen the terminals that were open when 2O last closed.
    #[serde(default = "yes")]
    pub restore_sessions: bool,
    /// Mini-Git view: "graph" | "tree".
    #[serde(default = "graph")]
    pub git_mini_view: String,
    /// Checks order: "newest" | "oldest".
    #[serde(default = "newest")]
    pub checks_order: String,
    /// Checks: hide tests that are already ticked.
    #[serde(default)]
    pub checks_open_only: bool,
    /// Explain each Git command before it runs.
    #[serde(default = "yes")]
    pub git_lessons: bool,
    /// Update the programs and plugins 2O knows once a day at start.
    #[serde(default = "yes")]
    pub auto_update: bool,
}

fn yes() -> bool {
    true
}

fn graph() -> String {
    "graph".to_string()
}

fn newest() -> String {
    "newest".to_string()
}

impl Default for UiConfig {
    fn default() -> Self {
        UiConfig {
            close_to_tray: true,
            restore_sessions: true,
            git_mini_view: graph(),
            checks_order: newest(),
            checks_open_only: false,
            git_lessons: true,
            auto_update: true,
        }
    }
}

impl UiConfig {
    /// Unknown values fall back to the default.
    pub fn git_mini_view_or_default(&self) -> &str {
        pick(&self.git_mini_view, &GIT_MINI_VIEWS)
    }

    pub fn checks_order_or_default(&self) -> &str {
        pick(&self.checks_order, &CHECKS_ORDERS)
    }

    pub fn warnings(&self) -> Vec<String> {
        let mut w = Vec::new();
        if !GIT_MINI_VIEWS.contains(&self.git_mini_view.as_str()) {
            w.push(format!(
                "Unknown mini-Git view \"{}\"; using \"graph\"",
                self.git_mini_view
            ));
        }
        if !CHECKS_ORDERS.contains(&self.checks_order.as_str()) {
            w.push(format!(
                "Unknown Checks order \"{}\"; using \"newest\"",
                self.checks_order
            ));
        }
        w
    }
}

fn pick<'a>(value: &'a str, allowed: &[&'static str; 2]) -> &'a str {
    if allowed.contains(&value) {
        value
    } else {
        allowed[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_config_without_stage_8_fields_loads() {
        let ui: UiConfig = serde_json::from_str(r#"{"closeToTray":true}"#).unwrap();
        assert_eq!(ui, UiConfig::default());
        assert!(ui.warnings().is_empty());
    }

    #[test]
    fn old_project_without_new_fields_loads() {
        let p: super::super::Project = serde_json::from_str(
            r##"{"id":"a","name":"A","path":"C:/a","color":"#112233","githubEnabled":false}"##,
        )
        .unwrap();
        assert_eq!(p.trust_agy_worktrees, None);
        assert!(!p.hide_ai && p.auto_fetch);
    }

    #[test]
    fn unknown_values_warn_and_fall_back() {
        let ui = UiConfig {
            git_mini_view: "list".into(),
            checks_order: "random".into(),
            ..UiConfig::default()
        };
        assert_eq!(ui.warnings().len(), 2);
        assert_eq!(ui.git_mini_view_or_default(), "graph");
        assert_eq!(ui.checks_order_or_default(), "newest");
    }

    #[test]
    fn known_values_are_kept() {
        let ui = UiConfig {
            git_mini_view: "tree".into(),
            checks_order: "oldest".into(),
            ..UiConfig::default()
        };
        assert!(ui.warnings().is_empty());
        assert_eq!(ui.git_mini_view_or_default(), "tree");
        assert_eq!(ui.checks_order_or_default(), "oldest");
    }
}
