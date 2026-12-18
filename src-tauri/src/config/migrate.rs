//! Upgrades of configs saved by older 2O versions.

use super::defaults::{ORCHESTRATOR_TEMPLATE, TASK_PROMPT_TEMPLATE};
use super::migrate_agents::migrate_agents;
use super::AppConfig;

/// The default instructions for Markdown plans (stage 1c before revision 2).
pub const V1_TEMPLATE: &str = include_str!("../../resources/orchestrator-v1.md");
/// The default instructions of revision 2 (JSON plans, at most ~8 steps per plan).
pub const V2_TEMPLATE: &str = include_str!("../../resources/orchestrator-v2.md");
/// The default instructions of revision 3 (one plan per request, before skills).
pub const V3_TEMPLATE: &str = include_str!("../../resources/orchestrator-v3.md");
/// The default instructions before stage 4 revision 1 (no word on waves or committing the plan).
pub const V4_TEMPLATE: &str = include_str!("../../resources/orchestrator-v4.md");
/// The default instructions before the glossary (stage 5).
pub const V5_TEMPLATE: &str = include_str!("../../resources/orchestrator-v5.md");
/// The default instructions before "Close wave" in the glossary (stage 5).
pub const V6_TEMPLATE: &str = include_str!("../../resources/orchestrator-v6.md");

fn same_text(a: &str, b: &str) -> bool {
    a.replace('\r', "").trim() == b.replace('\r', "").trim()
}

/// The template text that stage 1a saved before the real instructions existed.
pub const OLD_TEMPLATE_PLACEHOLDER: &str = "TODO: szablon w etapie 1c";

/// The default task prompt of the Markdown plans (stage 1c before revision 2).
pub const OLD_TASK_PROMPT: &str = "Wykonaj Krok {step} z planu {plan_path} (\"{plan_title}\", projekt {project_name}). Pracujesz w osobnym worktree na gałęzi {branch}. Po zakończeniu odhacz krok w pliku planu i zrób commit.";

/// The default task prompt of revision 2 (before skills).
pub const REV2_TASK_PROMPT: &str = "Wykonaj krok {step} z planu {plan_path} (\"{plan_title}\", projekt {project_name}). Pracujesz w osobnym worktree na gałęzi {branch}. Polecenie jest w polu \"task\" kroku o id {step}. Po zakończeniu ustaw \"done\": true przy tym kroku w pliku planu i zrób commit.";

/// The task prompt before agents were told to stay in their worktree ({skills} at the end).
pub const REV3_TASK_PROMPT: &str = "Wykonaj krok {step} z planu {plan_path} (\"{plan_title}\", projekt {project_name}). Pracujesz w osobnym worktree na gałęzi {branch}. Polecenie jest w polu \"task\" kroku o id {step}. Po zakończeniu ustaw \"done\": true przy tym kroku w pliku planu i zrób commit.{skills}";

/// Returns true when something changed (the caller saves the config).
pub fn migrate(cfg: &mut AppConfig) -> bool {
    let mut agents = migrate_agents(cfg);
    if [OLD_TASK_PROMPT, REV2_TASK_PROMPT, REV3_TASK_PROMPT]
        .contains(&cfg.task_prompt_template.as_str())
    {
        cfg.task_prompt_template = TASK_PROMPT_TEMPLATE.into();
        agents = true;
    }
    let t = &mut cfg.orchestrator.instructions_template;
    if t.trim() == OLD_TEMPLATE_PLACEHOLDER
        || t.trim().is_empty()
        || [
            V1_TEMPLATE,
            V2_TEMPLATE,
            V3_TEMPLATE,
            V4_TEMPLATE,
            V5_TEMPLATE,
            V6_TEMPLATE,
        ]
        .iter()
        .any(|old| same_text(t, old))
    {
        *t = ORCHESTRATOR_TEMPLATE.to_string();
        return true;
    }
    agents
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_config;

    #[test]
    fn default_template_has_the_placeholders() {
        let c = default_config();
        let t = &c.orchestrator.instructions_template;
        for p in [
            "{agents_table}",
            "{project_name}",
            "{today}",
            "{repos}",
            "{check_command}",
            ".plan.json",
            "\"dependsOn\"",
            "{skills}",
        ] {
            assert!(t.contains(p), "missing {p}");
        }
    }

    #[test]
    fn old_placeholder_becomes_the_real_template() {
        let mut c = default_config();
        c.orchestrator.instructions_template = OLD_TEMPLATE_PLACEHOLDER.into();
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        assert!(!migrate(&mut c));
    }

    #[test]
    fn old_default_task_prompt_is_replaced() {
        let mut c = default_config();
        c.task_prompt_template = OLD_TASK_PROMPT.into();
        assert!(migrate(&mut c));
        assert_eq!(c.task_prompt_template, TASK_PROMPT_TEMPLATE);
        c.task_prompt_template = REV3_TASK_PROMPT.into();
        assert!(migrate(&mut c));
        assert!(c.task_prompt_template.contains("poza swoim worktree"));
        c.task_prompt_template = REV2_TASK_PROMPT.into();
        assert!(migrate(&mut c));
        assert_eq!(c.task_prompt_template, TASK_PROMPT_TEMPLATE);
        c.task_prompt_template = "mine {step}".into();
        assert!(!migrate(&mut c));
    }

    #[test]
    fn unchanged_markdown_template_is_replaced() {
        let mut c = default_config();
        c.orchestrator.instructions_template = V1_TEMPLATE.replace('\n', "\r\n");
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        c.orchestrator.instructions_template = V2_TEMPLATE.into();
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        c.orchestrator.instructions_template = V3_TEMPLATE.into();
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        assert!(!same_text(V3_TEMPLATE, ORCHESTRATOR_TEMPLATE));
        c.orchestrator.instructions_template = V4_TEMPLATE.into();
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        assert!(ORCHESTRATOR_TEMPLATE.contains("zacommituj go w `targetBranch`"));
        c.orchestrator.instructions_template = V5_TEMPLATE.into();
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        assert!(!same_text(V5_TEMPLATE, ORCHESTRATOR_TEMPLATE));
        assert!(ORCHESTRATOR_TEMPLATE.contains("Słowniczek"));
        c.orchestrator.instructions_template = V6_TEMPLATE.into();
        assert!(migrate(&mut c));
        assert!(ORCHESTRATOR_TEMPLATE.contains("- Close wave — "));
    }

    #[test]
    fn edited_template_is_kept() {
        let mut c = default_config();
        c.orchestrator.instructions_template = "my own rules {agents_table}".into();
        assert!(!migrate(&mut c));
        assert_eq!(
            c.orchestrator.instructions_template,
            "my own rules {agents_table}"
        );
    }
}
