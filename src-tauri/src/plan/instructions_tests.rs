use std::path::Path;

use super::*;
use crate::config::defaults::default_config;
use crate::config::{Provider, SkillRule};
use crate::skills::inventory::{Entry, Kind};
use crate::skills::{ProviderSkills, Skill};

fn skill(n: &str, d: &str) -> Skill {
    Skill {
        name: n.into(),
        description: d.into(),
    }
}

fn entry(id: &str, kind: Kind, skills: &[&str]) -> Entry {
    let skills = skills.iter().map(|s| s.to_string()).collect();
    let (description, list_tokens, providers) = (String::new(), 0, vec![Provider::Claude]);
    Entry {
        id: id.into(),
        kind,
        description,
        providers,
        skills,
        list_tokens,
    }
}

fn base_vars<'a>(c: &'a crate::config::AppConfig, path: &'a Path) -> InstructionVars<'a> {
    InstructionVars {
        agents: &c.agents,
        project_name: "PG",
        project_path: path,
        today: "2026-12-16",
        check_command: "CHECK",
        skills: &[],
        policy: None,
        glossary_path: None,
    }
}

#[test]
fn renders_placeholders() {
    let c = default_config();
    let dir = tempfile::tempdir().unwrap();
    let gm = "[submodule \"a\"]\n\tpath = party-games\n";
    std::fs::write(dir.path().join(".gitmodules"), gm).unwrap();
    let mut vars = base_vars(&c, dir.path());
    vars.agents = &c.agents[..1];
    let t = render_instructions("{project_name} {today}\n{agents_table}", &vars);
    let exp = "PG 2026-12-16\n- `claude-sonnet` — Claude Sonnet — levels: low, medium, high, xhigh, max (default medium) — use for: Everyday features, fixes, tests, UI and docs.";
    assert_eq!(t, exp);
}

#[test]
fn lists_repositories_and_the_check_command() {
    let dir = tempfile::tempdir().unwrap();
    let gm = "[submodule \"a\"]\n\tpath = party-games\n";
    std::fs::write(dir.path().join(".gitmodules"), gm).unwrap();
    let c = default_config();
    let cmd = check_command(Path::new(r"C:\2O\o.exe"), Path::new(r"C:\d\config.json"));
    let mut vars = base_vars(&c, dir.path());
    vars.check_command = &cmd;
    let t = render_instructions("{repos}\n{check_command}", &vars);
    let root = dir.path().to_string_lossy().replace('\\', "/");
    let exp = format!("   - `{root}` — folder projektu\n   - `{root}/party-games` — submoduł `party-games`\n`\"C:/2O/o.exe\" --check-plan \"<ścieżka planu>\" --config \"C:/d/config.json\"`");
    assert_eq!(t, exp);
}

#[test]
fn utc_dates() {
    assert_eq!(date_utc(0), "1970-01-01");
    assert_eq!(date_utc(1_797_860_134_000), "2026-12-21");
    assert_eq!(date_utc(951_782_400_000), "2000-02-29");
}

#[test]
fn lists_skills_of_providers_that_have_agents() {
    let c = default_config();
    let skills = [
        ProviderSkills {
            provider: Provider::Claude,
            skills: vec![skill("ponytail", "Smallest change."), skill("deploy", "")],
        },
        ProviderSkills {
            provider: Provider::Antigravity,
            skills: vec![],
        },
        ProviderSkills {
            provider: Provider::Codex,
            skills: vec![skill("x", "y")],
        },
    ];
    let t = skills_list(&skills, &c.agents);
    assert_eq!(t, "   Claude (agenci `claude-sonnet`, `claude-opus`):\n   - `ponytail` — Smallest change.\n   - `deploy`\n   Antigravity (agenci `gemini-neon`, `gemini-carbon`, `gemini-helium`, `gemini-hydrogen`):\n   - (brak skilli)");
}

#[test]
fn agent_line_shows_only_active_levels() {
    let mut a = default_config().agents.remove(0);
    a.use_for = String::new();
    a.disabled_efforts = vec!["medium".into(), "max".into()];
    assert_eq!(
        agent_line(&a),
        "- `claude-sonnet` — Claude Sonnet — levels: low, high, xhigh (default low)"
    );
}

#[test]
fn omits_skill_only_when_off_for_all_agents_and_shows_modes() {
    let c = default_config();
    let entries = [
        entry("ponytail@ponytail", Kind::Plugin, &["ponytail:ponytail"]),
        entry("teach", Kind::Skill, &[]),
        entry("only-sonnet", Kind::Skill, &[]),
    ];
    let r1: Vec<SkillRule> = [
        r#"{"states":{"teach":"off"}}"#,
        r#"{"agentId":"claude-sonnet","states":{"only-sonnet":"off"}}"#,
        r#"{"projectId":"p1","modes":{"ponytail@ponytail":"ultra"}}"#,
    ]
    .iter()
    .map(|j| serde_json::from_str(j).unwrap())
    .collect();
    let sk = [ProviderSkills {
        provider: Provider::Claude,
        skills: vec![
            skill("ponytail:ponytail", "Smallest change."),
            skill("teach", "H"),
            skill("only-sonnet", "V"),
        ],
    }];
    let p = SkillsPolicy {
        entries: &entries,
        rules: &r1,
        project_id: Some("p1"),
    };
    let out = skills_list_with(&sk, &c.agents, Some(&p));
    assert!(out.contains("tryby stałe: `ponytail` (off, lite, full, ultra; teraz ultra)"));
    assert!(!out.contains("`teach`") && out.contains("`only-sonnet`"));
    let r2 = [serde_json::from_str(r#"{"states":{"ponytail@ponytail":"off"}}"#).unwrap()];
    let p2 = SkillsPolicy {
        entries: &entries,
        rules: &r2,
        project_id: None,
    };
    let out2 = skills_list_with(&sk, &c.agents, Some(&p2));
    assert!(!out2.contains("tryby stałe:") && !out2.contains("ponytail:ponytail"));
}
