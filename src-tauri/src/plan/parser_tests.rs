use super::*;

const FULL: &str = include_str!("../../tests/fixtures/plan_full.md");
const NO_AGENTS: &str = include_str!("../../tests/fixtures/plan_no_agents.md");
const POLISH: &str = include_str!("../../tests/fixtures/plan_polish.md");

#[test]
fn full_plan() {
    let p = parse_plan(FULL, "login", ".tasks/TODO-login.md");
    assert_eq!(p.title, "Login page");
    assert_eq!(p.status, "READY");
    assert_eq!(p.target_branch.as_deref(), Some("feat/login"));
    assert_eq!(p.steps.len(), 3, "code blocks are skipped");
    let s1 = &p.steps[0];
    assert_eq!(s1.title, "Form component `LoginForm`");
    assert_eq!(s1.files, ["src/login/Form.svelte", "src/login/form.ts"]);
    assert!(s1.done && p.steps[1].done && !p.steps[2].done);
    assert_eq!(s1.agent_id.as_deref(), Some("claude-sonnet"));
    assert!(s1.depends_on.is_empty());
    assert_eq!(s1.verify.as_deref(), Some("npm test"));
    assert_eq!(p.steps[1].agent_id.as_deref(), Some("gemini"));
    assert_eq!(p.steps[2].depends_on, [1, 2]);
    assert_eq!(
        p.steps[2].verify.as_deref(),
        Some("npm run check && npm test")
    );
    assert_eq!(
        p.handoff.as_deref(),
        Some("Steps 1-2 merged.\nNext: step 3.")
    );
}

#[test]
fn plan_without_agents() {
    let p = parse_plan(NO_AGENTS, "cleanup", "f");
    assert_eq!(p.status, "DRAFT");
    assert!(p.target_branch.is_none() && p.handoff.is_none());
    assert!(p.steps.iter().all(|s| s.agent_id.is_none()));
    assert_eq!(p.steps[0].files, ["src/old/a.ts"]);
    assert_eq!(p.steps[0].title, "Remove dead code in `src/old/a.ts`");
    assert_eq!(p.steps[1].depends_on, [1]);
}

#[test]
fn polish_keywords() {
    let p = parse_plan(POLISH, "logowanie", "f");
    assert_eq!(p.title, "Strona logowania");
    assert_eq!(p.target_branch.as_deref(), Some("feat/logowanie"));
    assert_eq!(p.steps.len(), 2);
    assert!(p.steps[0].depends_on.is_empty());
    assert_eq!(p.steps[0].verify.as_deref(), Some("npm test"));
    assert_eq!(p.steps[1].depends_on, [1]);
    assert!(p.steps[1].done);
}

#[test]
fn empty_file_gives_an_empty_plan_titled_by_slug() {
    let p = parse_plan("", "x", "f");
    assert_eq!(p.title, "x");
    assert!(p.steps.is_empty());
}
