use std::fs;

use super::*;
use crate::config::defaults::default_config;
use crate::skills::catalog;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn md(name: &str, description: &str) -> String {
    format!("---\nname: {name}\ndescription: {description}\n---\nbody {name}\n")
}

/// Claude: `teach` and the plugin ponytail; Antigravity: its own copy of ponytail.
fn home() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let h = dir.path();
    write(
        &h.join(".claude/skills/teach/SKILL.md"),
        &md("teach", "abc"),
    );
    let plugin = h.join("cache/ponytail");
    write(
        &plugin.join(".claude-plugin/plugin.json"),
        r#"{"name":"ponytail","description":"Lazy"}"#,
    );
    for (base, skill) in [(&plugin, "ponytail"), (&plugin, "ponytail-review")] {
        write(
            &base.join("skills").join(skill).join("SKILL.md"),
            &md(skill, &"x".repeat(300)),
        );
        let agy = h.join(".gemini/config/plugins/ponytail/skills");
        write(&agy.join(skill).join("SKILL.md"), &md(skill, "agy"));
    }
    write(&plugin.join("agents/helper.md"), &md("helper", "h"));
    let elsewhere = r#"[{"scope":"project","projectPath":"C:/nope","installPath":"C:/nope"}]"#;
    let list = serde_json::json!({"version": 2, "plugins": {
        "ponytail@ponytail": [{"scope": "user", "installPath": plugin}],
        "other@x": serde_json::from_str::<serde_json::Value>(elsewhere).unwrap(),
    }});
    write(
        &h.join(".claude/plugins/installed_plugins.json"),
        &list.to_string(),
    );
    dir
}

fn cfg(project: &Path) -> AppConfig {
    let mut v = serde_json::to_value(default_config()).unwrap();
    v["projects"] = serde_json::json!([{"id": "p", "name": "P", "path": project,
        "color": "#112233", "githubEnabled": false}]);
    v["skillRules"] = serde_json::json!([{"states": {"ponytail@ponytail": "off", "teach": "off"}}]);
    serde_json::from_value(v).unwrap()
}

fn scope(json: &str) -> SkillScope {
    serde_json::from_str(json).unwrap()
}

#[test]
fn catalog_has_the_skills_of_plugins() {
    let home = home();
    let project = tempfile::tempdir().unwrap();
    let c = catalog(Some(home.path()), project.path());
    let names = |i: usize| c[i].skills.iter().map(|s| &s.name).collect::<Vec<_>>();
    assert_eq!(
        names(0),
        ["ponytail:ponytail", "ponytail:ponytail-review", "teach"]
    );
    assert_eq!(names(1), ["ponytail", "ponytail-review"]);
    assert!(c[0].has("ponytail-review") && c[0].has("ponytail:ponytail-review"));
    assert!(!c[0].has("other:ponytail-review") && c[1].has("ponytail-review"));
    assert!(c[0].skills[0].description.chars().count() <= 201);
}

#[test]
fn one_row_per_skill_and_plugin_with_tokens_of_full_descriptions() {
    let home = home();
    let all = effective(&default_config(), Some(home.path()), Session::default());
    let ids: Vec<_> = all.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["ponytail-review", "ponytail@ponytail", "teach"]);
    let (review, plugin, teach) = (&all[0], &all[1], &all[2]);
    assert_eq!(review.providers, [Provider::Antigravity]);
    assert!(!review.enforced && review.levels.is_empty());
    assert_eq!(plugin.providers, [Provider::Claude, Provider::Antigravity]);
    assert_eq!(
        (plugin.kind, plugin.name.as_str()),
        (Kind::Plugin, "ponytail")
    );
    assert_eq!(plugin.levels, ["off", "lite", "full", "ultra"]);
    assert_eq!(plugin.description, "Lazy");
    // Names (17 + 24 + 15) and full descriptions (300 + 300 + 1), four characters a token.
    assert_eq!(plugin.list_tokens, 165);
    assert_eq!((teach.list_tokens, teach.enforced), (2, true));
    let json = serde_json::to_value(teach).unwrap();
    assert_eq!(
        (&json["state"], &json["source"]),
        (&"default".into(), &"default".into())
    );
}

#[test]
fn a_step_gets_rules_then_its_plan_then_the_board() {
    let home = home();
    let project = tempfile::tempdir().unwrap();
    write(
        &project.path().join(".tasks/a.plan.json"),
        r#"{"version":1,"title":"t","steps":[
            {"id":1,"title":"a","task":"t","agent":"claude-opus","dependsOn":[],"files":[],"modes":{"ponytail":"ultra"}},
            {"id":2,"title":"b","task":"t","agent":"gemini-neon","dependsOn":[],"files":[],"skills":["ponytail"]}]}"#,
    );
    let (cfg, choices) = (cfg(project.path()), project.path().join("c.json"));
    let get = |s: &str| effective_for(&cfg, Some(home.path()), &choices, &scope(s));
    let row = |s: &str, id: &str| get(s).unwrap().into_iter().find(|e| e.id == id).unwrap();
    let id = "ponytail@ponytail";
    let step = r#"{"projectId":"p","planId":"a","step":1}"#;

    assert_eq!(row("{}", id).state, Some(SkillState::Off));
    let r = row(step, id);
    assert_eq!(
        (r.state, r.level.as_deref()),
        (Some(SkillState::On), Some("ultra"))
    );
    assert_eq!((r.source, r.enforced), (Source::Plan, true));
    assert_eq!(row(step, "teach").source, Source::All);
    let agy = row(r#"{"projectId":"p","planId":"a","step":2}"#, id);
    assert_eq!((agy.state, agy.enforced), (Some(SkillState::On), false));

    let off = serde_json::from_str(r#"{"states":{"ponytail@ponytail":"off"}}"#).unwrap();
    step_choices::save(&choices, "p", "a", &[1], Some(off)).unwrap();
    let r = row(step, id);
    assert_eq!((r.state, r.source), (Some(SkillState::Off), Source::Board));

    for (bad, why) in [
        (r#"{"projectId":"x"}"#, "Project not found: x"),
        (r#"{"agentId":"x"}"#, "Agent not found: x"),
        (
            r#"{"projectId":"p","planId":"../a"}"#,
            "Plan not found: ../a",
        ),
        (
            r#"{"projectId":"p","planId":"a","step":9}"#,
            "Step 9 not found in a",
        ),
    ] {
        assert_eq!(get(bad).unwrap_err(), why);
    }
}
