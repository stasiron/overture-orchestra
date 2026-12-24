use super::*;
use crate::config::SkillState;

fn choice(json: &str) -> SkillChoice {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_wave_is_saved_at_once_and_goes_back_to_the_plan() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("sub").join(FILE);
    assert!(list(&p, "p1").is_empty());
    let ultra = choice(r#"{"states":{"teach":"off"},"modes":{"ponytail@ponytail":"ultra"}}"#);
    save(&p, "p1", "pg/login", &[1, 2, 3], Some(ultra.clone())).unwrap();
    save(&p, "p2", "pg/login", &[1], Some(ultra.clone())).unwrap();
    assert_eq!(list(&p, "p1").len(), 3);
    assert_eq!(find(&p, "p1", "pg/login", 2), Some(ultra));
    assert_eq!(find(&p, "p1", "login", 2), None);
    assert!(!p.with_extension("json.tmp").exists());

    let lite = choice(r#"{"modes":{"ponytail@ponytail":"lite"}}"#);
    save(&p, "p1", "pg/login", &[2], Some(lite.clone())).unwrap();
    assert_eq!(find(&p, "p1", "pg/login", 2), Some(lite));
    save(&p, "p1", "pg/login", &[1, 2], None).unwrap();
    save(&p, "p1", "pg/login", &[3], Some(SkillChoice::default())).unwrap();
    assert!(list(&p, "p1").is_empty());
    assert_eq!(list(&p, "p2").len(), 1);
}

#[test]
fn an_unknown_level_is_refused_and_a_broken_file_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(FILE);
    let bad = choice(r#"{"modes":{"ponytail@ponytail":"mega"}}"#);
    let error = save(&p, "p", "a", &[1], Some(bad)).unwrap_err().to_string();
    assert!(error.contains("no level \"mega\""), "{error}");
    assert!(!p.exists());
    std::fs::write(&p, "{ not json").unwrap();
    assert!(list(&p, "p").is_empty());
}

#[test]
fn records_are_flat_camel_case() {
    let record = StepSkills {
        project_id: "p".into(),
        plan_id: "a".into(),
        step: 1,
        choice: SkillChoice {
            states: [("teach".to_string(), SkillState::On)].into(),
            ..Default::default()
        },
    };
    assert_eq!(
        serde_json::to_string(&record).unwrap(),
        r#"{"projectId":"p","planId":"a","step":1,"states":{"teach":"on"},"modes":{}}"#
    );
}
