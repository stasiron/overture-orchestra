pub use super::catalog::{default_agents, CLAUDE_EFFORTS};
use super::model::*;

/// 2 = agent profiles with model and effort levels; 3 = Gemini Helium and catalog "use for" texts.
pub const CONFIG_VERSION: u32 = 3;

pub const PROJECT_PALETTE: [&str; 10] = [
    "#E4572E", "#29B6F6", "#66BB6A", "#FFCA28", "#AB47BC", "#26A69A", "#EF5350", "#8D6E63",
    "#5C6BC0", "#EC407A",
];

/// Default orchestrator instructions (the only contract 2O has with the models).
pub const ORCHESTRATOR_TEMPLATE: &str = include_str!("../../resources/orchestrator-default.md");

pub const TASK_PROMPT_TEMPLATE: &str = "Wykonaj krok {step} z planu {plan_path} (\"{plan_title}\", projekt {project_name}). Pracujesz w osobnym worktree na gałęzi {branch}. Polecenie jest w polu \"task\" kroku o id {step}. Po zakończeniu ustaw \"done\": true przy tym kroku w pliku planu w swoim worktree i zrób commit. Nie zmieniaj plików poza swoim worktree.{skills}";

pub fn default_config() -> AppConfig {
    AppConfig {
        version: CONFIG_VERSION,
        projects: Vec::new(),
        agents: default_agents(),
        orchestrator: OrchestratorConfig {
            agent_id: "claude-opus".into(),
            effort: Some("high".into()),
            instructions_template: ORCHESTRATOR_TEMPLATE.into(),
            review: auto(),
        },
        task_prompt_template: TASK_PROMPT_TEMPLATE.into(),
        parallel_limits: ParallelLimits {
            claude: 3,
            antigravity: 3,
            codex: 3,
            custom: 3,
        },
        worktree_root: None,
        ui: UiConfig::default(),
        disabled_providers: vec![],
        local_model: Default::default(),
        skill_rules: vec![],
        learning: Default::default(),
    }
}

/// First palette color not in `used` (case-insensitive); when all are used, cycles by count.
pub fn next_project_color(used: &[String]) -> String {
    PROJECT_PALETTE
        .iter()
        .find(|c| !used.iter().any(|u| u.eq_ignore_ascii_case(c)))
        .unwrap_or(&PROJECT_PALETTE[used.len() % PROJECT_PALETTE.len()])
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::validate::validate;

    #[test]
    fn default_config_is_valid() {
        assert!(validate(&default_config()).is_empty());
    }

    #[test]
    fn default_agents_and_orchestrator() {
        let c = default_config();
        let ids: Vec<_> = c.agents.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "claude-sonnet",
                "claude-opus",
                "gemini-neon",
                "gemini-carbon",
                "gemini-helium",
                "gemini-hydrogen"
            ]
        );
        assert_eq!(c.orchestrator.agent_id, "claude-opus");
        assert!(c.agents[2].instructions_args.is_none());
        assert_eq!(c.agents[3].efforts, ["low", "medium", "high"]);
    }

    #[test]
    fn next_color_picks_first_unused() {
        assert_eq!(next_project_color(&[]), "#E4572E");
        assert_eq!(next_project_color(&["#e4572e".into()]), "#29B6F6");
        assert_eq!(next_project_color(&["#29B6F6".into()]), "#E4572E");
    }

    #[test]
    fn next_color_cycles_when_palette_exhausted() {
        let mut used: Vec<String> = PROJECT_PALETTE.iter().map(|s| s.to_string()).collect();
        assert_eq!(next_project_color(&used), "#E4572E");
        used.push("#E4572E".into());
        assert_eq!(next_project_color(&used), "#29B6F6");
    }
}
