use super::*;
use crate::config::Provider;
use crate::skills::inventory::Kind;

const ID: &str = "ponytail@ponytail";

fn levels() -> Vec<String> {
    ["off", "lite", "full", "ultra"].map(String::from).to_vec()
}

fn choice(states: &[(&str, SkillState)], modes: &[(&str, &str)]) -> SkillChoice {
    SkillChoice {
        states: states.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        modes: modes
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

fn state(s: SkillState) -> SkillChoice {
    choice(&[(ID, s)], &[])
}

fn level(l: &str) -> SkillChoice {
    choice(&[], &[(ID, l)])
}

fn rule(project: Option<&str>, agent: Option<&str>, choice: SkillChoice) -> SkillRule {
    SkillRule {
        project_id: project.map(String::from),
        agent_id: agent.map(String::from),
        choice,
    }
}

fn result(layers: &[Layer]) -> (Option<SkillState>, Option<String>, Source) {
    let r = resolve(ID, &levels(), layers);
    (r.state, r.level, r.source)
}

#[test]
fn nothing_set_keeps_the_users_own_setting() {
    let other = [(Source::All, choice(&[("teach", SkillState::Off)], &[]))];
    assert_eq!(result(&other), (None, None, Source::Default));
}

#[test]
fn each_source_beats_all_weaker_ones() {
    // Strongest first on purpose: the order in the config does not matter.
    let rules = [
        rule(Some("p"), Some("a"), level("ultra")),
        rule(Some("p"), None, level("full")),
        rule(None, Some("a"), level("lite")),
        rule(None, None, level("off")),
    ];
    let of = |p, a| result(&rule_layers(&rules, p, a));
    let is = |l: &str, s| (None, Some(l.to_string()), s);
    assert_eq!(of(None, None), is("off", Source::All));
    assert_eq!(of(Some("other"), Some("other")), is("off", Source::All));
    assert_eq!(of(None, Some("a")), is("lite", Source::Model));
    assert_eq!(of(Some("p"), None), is("full", Source::Project));
    assert_eq!(of(Some("other"), Some("a")), is("lite", Source::Model));
    assert_eq!(of(Some("p"), Some("a")), is("ultra", Source::ProjectModel));
    let mut layers = rule_layers(&rules, Some("p"), Some("a"));
    layers.push((Source::Plan, level("lite")));
    assert_eq!(result(&layers), is("lite", Source::Plan));
    layers.push((Source::Board, level("full")));
    assert_eq!(result(&layers), is("full", Source::Board));
}

#[test]
fn ids_are_resolved_separately() {
    let layers = [
        (Source::All, choice(&[("teach", SkillState::Off)], &[])),
        (Source::Project, state(SkillState::On)),
    ];
    let teach = resolve("teach", &[], &layers);
    assert_eq!(
        (teach.state, teach.source),
        (Some(SkillState::Off), Source::All)
    );
    assert_eq!(
        result(&layers),
        (Some(SkillState::On), None, Source::Project)
    );
}

#[test]
fn a_level_wakes_a_plugin_only_from_a_stronger_source() {
    let off = Some(SkillState::Off);
    let both = choice(&[(ID, SkillState::Off)], &[(ID, "ultra")]);
    assert_eq!(
        result(&[(Source::Project, both)]),
        (off, None, Source::Project)
    );
    let weaker = [
        (Source::All, level("ultra")),
        (Source::Model, state(SkillState::Off)),
    ];
    assert_eq!(result(&weaker), (off, None, Source::Model));
    let stronger = [
        (Source::All, state(SkillState::Off)),
        (Source::Plan, level("ultra")),
    ];
    let on = (Some(SkillState::On), Some("ultra".into()), Source::Plan);
    assert_eq!(result(&stronger), on);
    let still_off = [
        (Source::All, state(SkillState::Off)),
        (Source::Plan, level("off")),
    ];
    assert_eq!(result(&still_off), (off, None, Source::All));
}

#[test]
fn unknown_levels_are_ignored() {
    let layers = [(Source::All, level("lite")), (Source::Plan, level("mega"))];
    assert_eq!(result(&layers), (None, Some("lite".into()), Source::All));
    assert_eq!(resolve(ID, &[], &layers).level, None);
}

#[test]
fn a_plan_names_skills_and_plugins_loosely() {
    let entry = |id: &str, kind, skills: &[&str]| Entry {
        id: id.into(),
        kind,
        description: String::new(),
        providers: vec![Provider::Claude],
        skills: skills.iter().map(|s| s.to_string()).collect(),
        list_tokens: 0,
    };
    let entries = [
        entry("lean", Kind::Skill, &[]),
        entry(ID, Kind::Plugin, &["ponytail:ponytail-review"]),
        entry("other@x", Kind::Plugin, &["other:lean"]),
    ];
    let modes = BTreeMap::from([("ponytail".to_string(), "ultra".to_string())]);
    let on = SkillState::On;
    for name in ["ponytail:ponytail-review", "ponytail-review"] {
        let c = plan_choice(&entries, &[name.into()], &modes);
        assert_eq!(c, choice(&[(ID, on)], &[(ID, "ultra")]));
    }
    // The skill with exactly this name wins over a plugin's; unknown names are left out.
    let c = plan_choice(&entries, &["lean".into(), "nope".into()], &BTreeMap::new());
    assert_eq!(c, choice(&[("lean", on)], &[]));
}
