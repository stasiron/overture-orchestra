use std::fs;
use std::path::Path;

use super::*;
use crate::config::defaults::default_config;
use crate::config::{Project, SkillRule};

pub(super) fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn md(name: &str) -> String {
    format!("---\nname: {name}\ndescription: desc\n---\nbody\n")
}

/// Fake home with Claude plugins `understand-anything@ua` and `ponytail@ponytail`,
/// Claude/agy skill `teach`, and optional Antigravity `ponytail`.
pub(super) fn fake_home(agy_ponytail: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let h = dir.path();
    write(&h.join(".claude/skills/teach/SKILL.md"), &md("teach"));
    write(
        &h.join(".gemini/config/skills/teach/SKILL.md"),
        &md("teach"),
    );
    let ua = h.join("cache/ua");
    write(&ua.join("skills/understand/SKILL.md"), &md("understand"));
    let pt = h.join("cache/pt");
    write(&pt.join("skills/ponytail/SKILL.md"), &md("ponytail"));
    write(
        &pt.join("skills/ponytail-review/SKILL.md"),
        &md("ponytail-review"),
    );
    if agy_ponytail {
        let agy = h.join(".gemini/config/plugins/ponytail/skills");
        write(&agy.join("ponytail/SKILL.md"), &md("ponytail"));
    }
    let list = serde_json::json!({"version": 2, "plugins": {
        "understand-anything@ua": [{"scope": "user", "installPath": ua}],
        "ponytail@ponytail": [{"scope": "user", "installPath": pt}],
    }});
    write(
        &h.join(".claude/plugins/installed_plugins.json"),
        &list.to_string(),
    );
    dir
}

pub(super) fn cfg_with_project(path: &Path) -> AppConfig {
    let mut cfg = default_config();
    for a in &mut cfg.agents {
        a.command = "cmd".into();
    }
    cfg.projects.push(Project {
        id: "p1".into(),
        name: "Demo".into(),
        path: path.to_string_lossy().to_string(),
        color: "#112233".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    cfg
}

#[test]
fn slash_command_enables_turned_off_plugin_or_skill() {
    let home = fake_home(false);
    let proj = tempfile::tempdir().unwrap();
    let mut cfg = cfg_with_project(proj.path());
    cfg.skill_rules = vec![SkillRule {
        choice: serde_json::from_str(r#"{"states":{"ponytail@ponytail":"off","teach":"off"}}"#)
            .unwrap(),
        ..Default::default()
    }];
    let claude = cfg.agents.iter().find(|a| a.id == "claude-sonnet").unwrap();
    let p = &cfg.projects[0];
    let run = |prompt: &str| {
        resolve_session(&cfg, Some(home.path()), p, claude, None, None, Some(prompt)).choice
    };

    let base = run("hi");
    assert_eq!(base.states["understand-anything@ua"], SkillState::Off);
    assert_eq!(base.states["ponytail@ponytail"], SkillState::Off);
    assert_eq!(base.states["teach"], SkillState::Off);

    for prompt in ["/understand", " /understand-anything:understand src/"] {
        assert_eq!(run(prompt).states["understand-anything@ua"], SkillState::On);
    }
    assert_eq!(
        run("/ponytail:ponytail-review").states["ponytail@ponytail"],
        SkillState::On
    );
    assert_eq!(run("/teach").states["teach"], SkillState::On);
}
