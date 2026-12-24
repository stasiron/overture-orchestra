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
