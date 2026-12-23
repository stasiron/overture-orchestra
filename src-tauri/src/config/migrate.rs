//! Upgrades of configs saved by older 2O versions.

use super::defaults::{ORCHESTRATOR_TEMPLATE, TASK_PROMPT_TEMPLATE};
use super::migrate_agents::migrate_agents;
use super::AppConfig;

/// Earlier default instructions, oldest first: Markdown plans (v1), JSON plans (v2), one plan per
/// request (v3), before waves (v4), before the glossary (v5), before "Close wave" (v6),
/// before the stage 5 glossary additions (v7), before glossary groups and checks (v8), before the rules
/// for picking agents and levels (v9), before the round Branches description (v10), before the local model glossary (v11),
/// before the stage 8 glossary additions and the Claude 5.6 levels (v12), before the stage 9 glossary additions (v13),
/// before the even split between providers and the bug log (v14), before the Git and team work glossary (v15),
/// before the summaries and local chat glossary (v16), before "Not installed", "Cost", "Ponytail" and "Programs" (v17),
/// before new programs showed without a restart (v18). A config holding one gets the new default.
pub const OLD_TEMPLATES: [&str; 18] = [
    include_str!("../../resources/orchestrator-v1.md"),
    include_str!("../../resources/orchestrator-v2.md"),
    include_str!("../../resources/orchestrator-v3.md"),
    include_str!("../../resources/orchestrator-v4.md"),
    include_str!("../../resources/orchestrator-v5.md"),
    include_str!("../../resources/orchestrator-v6.md"),
    include_str!("../../resources/orchestrator-v7.md"),
    include_str!("../../resources/orchestrator-v8.md"),
    include_str!("../../resources/orchestrator-v9.md"),
    include_str!("../../resources/orchestrator-v10.md"),
    include_str!("../../resources/orchestrator-v11.md"),
    include_str!("../../resources/orchestrator-v12.md"),
    include_str!("../../resources/orchestrator-v13.md"),
    include_str!("../../resources/orchestrator-v14.md"),
    include_str!("../../resources/orchestrator-v15.md"),
    include_str!("../../resources/orchestrator-v16.md"),
    include_str!("../../resources/orchestrator-v17.md"),
    include_str!("../../resources/orchestrator-v18.md"),
];

fn same_text(a: &str, b: &str) -> bool {
    a.replace('\r', "").trim() == b.replace('\r', "").trim()
}

/// The template text of stage 1a.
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
        || OLD_TEMPLATES.iter().any(|old| same_text(t, old))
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
    fn unchanged_old_templates_are_replaced() {
        let mut c = default_config();
        c.orchestrator.instructions_template = OLD_TEMPLATES[0].replace('\n', "\r\n");
        assert!(migrate(&mut c));
        assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        for old in OLD_TEMPLATES {
            assert!(!same_text(old, ORCHESTRATOR_TEMPLATE));
            c.orchestrator.instructions_template = old.into();
            assert!(migrate(&mut c));
            assert_eq!(c.orchestrator.instructions_template, ORCHESTRATOR_TEMPLATE);
        }
        assert!(ORCHESTRATOR_TEMPLATE.contains("zacommituj go w `targetBranch`"));
        assert!(ORCHESTRATOR_TEMPLATE.contains("- Close wave — "));
        assert!(ORCHESTRATOR_TEMPLATE.contains("- Run anyway — "));
        assert!(ORCHESTRATOR_TEMPLATE.contains("- Copy to all — "));
        assert!(ORCHESTRATOR_TEMPLATE.contains("- Hide AI features — "));
        assert!(ORCHESTRATOR_TEMPLATE.contains("- Ask about this — "));
        assert!(ORCHESTRATOR_TEMPLATE.contains("Poziom myślenia dla Gemini:"));
        assert!(ORCHESTRATOR_TEMPLATE.contains("date,plan,step,author,fixer,found_by,bug"));
    }

    #[test]
    fn edited_template_is_kept() {
        let mut c = default_config();
        c.orchestrator.instructions_template = "my own rules {agents_table}".into();
        assert!(!migrate(&mut c));
        assert!(c.orchestrator.instructions_template.starts_with("my own"));
    }
}
