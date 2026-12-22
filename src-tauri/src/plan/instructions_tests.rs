use std::path::Path;

use super::*;
use crate::config::defaults::default_config;

#[test]
fn renders_placeholders() {
    let c = default_config();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".gitmodules"),
        "[submodule \"a\"]\n\tpath = party-games\n",
    )
    .unwrap();
    let vars = InstructionVars {
        agents: &c.agents[..1],
        project_name: "PG",
        project_path: dir.path(),
        today: "2026-12-16",
        check_command: "CHECK",
        skills: &[],
    };
    let t = render_instructions("{project_name} {today}\n{agents_table}", &vars);
    assert_eq!(
        t,
        "PG 2026-12-16\n- `claude-sonnet` — Claude Sonnet — levels: low, medium, high, xhigh, max \
         (default medium) — use for: Everyday features, fixes, tests, UI and docs."
    );
}

#[test]
fn lists_repositories_and_the_check_command() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(".gitmodules"),
        "[submodule \"a\"]\n\tpath = party-games\n",
    )
    .unwrap();
    let c = default_config();
    let vars = InstructionVars {
        agents: &c.agents,
        project_name: "PG",
        project_path: dir.path(),
        today: "x",
        check_command: &check_command(Path::new(r"C:\2O\o.exe"), Path::new(r"C:\d\config.json")),
        skills: &[],
    };
    let t = render_instructions("{repos}\n{check_command}", &vars);
    let root = dir.path().to_string_lossy().replace('\\', "/");
    assert_eq!(
        t,
        format!(
            "   - `{root}` — folder projektu\n   - `{root}/party-games` — submoduł `party-games`\n\
             `\"C:/2O/o.exe\" --check-plan \"<ścieżka planu>\" --config \"C:/d/config.json\"`"
        )
    );
}

#[test]
fn utc_dates() {
    assert_eq!(date_utc(0), "1970-01-01");
    assert_eq!(date_utc(1_797_860_134_000), "2026-12-21");
    assert_eq!(date_utc(951_782_400_000), "2000-02-29");
}

#[test]
fn lists_skills_of_providers_that_have_agents() {
    use crate::config::Provider;
    use crate::skills::{ProviderSkills, Skill};
    let c = default_config();
    let skill = |n: &str, d: &str| Skill {
        name: n.into(),
        description: d.into(),
    };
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
    assert_eq!(
        t,
        "   Claude (agenci `claude-sonnet`, `claude-opus`):\n   - `ponytail` — Smallest change.\n   - `deploy`\n   Antigravity (agenci `gemini-neon`, `gemini-carbon`, `gemini-helium`, `gemini-hydrogen`):\n   - (brak skilli)"
    );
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
