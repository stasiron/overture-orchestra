use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::config::defaults::default_config;
use crate::config::{Provider, SkillChoice, SkillRule, SkillState};
use crate::skills::effective::{effective, Session};
use crate::skills::inventory::{Entry, Kind};
use crate::skills::policy::{builtin_choice, resolve, Resolved, Source};

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn builtin_default_state_turns_only_understand_anything_off() {
    let entry = |id: &str| Entry {
        id: id.into(),
        kind: Kind::Plugin,
        description: String::new(),
        providers: vec![Provider::Claude],
        skills: vec![],
        list_tokens: 0,
    };
    let ua = entry("understand-anything@ua");
    let pt = entry("ponytail@ponytail");
    let built = builtin_choice(&[ua.clone(), pt.clone()]);
    assert_eq!(
        built.states,
        BTreeMap::from([(ua.id.clone(), SkillState::Off)])
    );
    let base = [(Source::Default, built.clone())];
    assert_eq!(
        resolve(&ua.id, &[], &base),
        Resolved {
            state: Some(SkillState::Off),
            level: None,
            source: Source::Default,
        }
    );
    assert_eq!(
        resolve(&pt.id, &[], &base),
        Resolved {
            state: None,
            level: None,
            source: Source::Default,
        }
    );
    let on = SkillChoice {
        states: BTreeMap::from([(ua.id.clone(), SkillState::On)]),
        modes: BTreeMap::new(),
    };
    let layers = [(Source::Default, built), (Source::All, on)];
    assert_eq!(
        resolve(&ua.id, &[], &layers),
        Resolved {
            state: Some(SkillState::On),
            level: None,
            source: Source::All,
        }
    );
}

#[test]
fn effective_shows_understand_anything_off_by_default_and_overridable() {
    let dir = tempfile::tempdir().unwrap();
    let h = dir.path();
    let ua = h.join("cache/ua");
    write(
        &ua.join("skills/understand/SKILL.md"),
        "---\nname: understand\ndescription: map\n---\n",
    );
    write(
        &h.join(".claude/skills/teach/SKILL.md"),
        "---\nname: teach\ndescription: t\n---\n",
    );
    let list = serde_json::json!({"version": 2, "plugins": {
        "understand-anything@ua": [{"scope": "user", "installPath": ua}],
    }});
    write(
        &h.join(".claude/plugins/installed_plugins.json"),
        &list.to_string(),
    );

    let rows = effective(&default_config(), Some(h), Session::default());
    let ua_row = rows
        .iter()
        .find(|e| e.id == "understand-anything@ua")
        .unwrap();
    let teach_row = rows.iter().find(|e| e.id == "teach").unwrap();
    assert_eq!(
        (ua_row.state, ua_row.source),
        (Some(SkillState::Off), Source::Default)
    );
    assert_eq!((teach_row.state, teach_row.source), (None, Source::Default));

    let mut cfg = default_config();
    cfg.skill_rules = vec![SkillRule {
        choice: serde_json::from_str(r#"{"states":{"understand-anything@ua":"on"}}"#).unwrap(),
        ..Default::default()
    }];
    let on = effective(&cfg, Some(h), Session::default());
    let ua_on = on
        .iter()
        .find(|e| e.id == "understand-anything@ua")
        .unwrap();
    assert_eq!(
        (ua_on.state, ua_on.source),
        (Some(SkillState::On), Source::All)
    );
}
