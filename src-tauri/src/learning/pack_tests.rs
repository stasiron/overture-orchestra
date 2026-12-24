use serde_json::{json, Value};

use super::pack::MAX_BYTES;
use super::{load_pack, status, PACK_FILE};

fn valid() -> Value {
    let svg = "<svg></svg>";
    json!({
        "format": 1, "version": "0.10.0", "language": "pl", "extra": true,
        "buddy": {"id": "bit", "name": "Bit",
            "poses": {"idle": svg, "walk": svg, "talk": svg, "think": svg, "sleep": svg}},
        "labels": {"more": "Więcej"},
        "concepts": [{"id": "commit", "topic": "git", "title": "Commit", "short": "s",
            "full": "f", "why": "w", "example": ""}],
        "reactions": [{"event": "git.commit", "concept": "commit", "text": "t"}]
    })
}

fn error_of(pack: Value) -> String {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(PACK_FILE), pack.to_string()).unwrap();
    let s = status(dir.path());
    assert!(s.pack.is_none());
    s.error.unwrap()
}

#[test]
fn missing_file_is_not_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let s = status(dir.path());
    assert!(s.pack.is_none() && s.error.is_none());
    assert!(s
        .url
        .ends_with(&format!("/v{}/learning-pack.json", s.app_version)));
}

#[test]
fn valid_pack_loads_without_wizard() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(PACK_FILE);
    std::fs::write(&path, valid().to_string()).unwrap();
    let (pack, warning) = load_pack(&path).unwrap().unwrap();
    assert!(warning.is_none());
    assert!(pack.wizard.is_none() && !pack.reactions[0].important);
}

#[test]
fn every_reason_to_reject_a_pack() {
    let mut format = valid();
    format["format"] = json!(2);
    assert!(error_of(format).contains("format"));

    let mut duplicate = valid();
    let first = duplicate["concepts"][0].clone();
    duplicate["concepts"].as_array_mut().unwrap().push(first);
    assert!(error_of(duplicate).contains("repeats"));

    let mut unknown = valid();
    unknown["reactions"][0]["concept"] = json!("nope");
    assert!(error_of(unknown).contains("missing concept \"nope\""));

    let mut no_pose = valid();
    let poses = no_pose["buddy"]["poses"].as_object_mut().unwrap();
    poses.remove("walk");
    assert!(error_of(no_pose).contains("walk"));

    let mut not_svg = valid();
    not_svg["buddy"]["poses"]["sleep"] = json!("<html>");
    assert!(error_of(not_svg).contains("sleep"));

    let mut large = valid();
    large["padding"] = json!("x".repeat(MAX_BYTES as usize));
    assert!(error_of(large).contains("5 MB"));
}

#[test]
fn bad_wizard_is_dropped_and_the_rest_works() {
    let question = json!({"id": "q", "ask": "a", "why": "w", "missing": "m",
        "askAbout": "a", "prefix": "p", "options": []});
    let good = json!({"labels": {}, "rules": [],
        "kinds": [{"id": "k", "label": "l", "match": ["x"], "questions": [question]}],
        "askFirst": {"label": "l", "why": "w", "text": "t", "on": true}});
    let mut twice = good.clone();
    twice["kinds"][0]["id"] = json!("q");
    let mut empty = good.clone();
    empty["kinds"] = json!([]);
    for (wizard, ok) in [
        (good, true),
        (twice, false),
        (empty, false),
        (json!({"kinds": 1}), false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut pack = valid();
        pack["wizard"] = wizard;
        std::fs::write(dir.path().join(PACK_FILE), pack.to_string()).unwrap();
        let s = status(dir.path());
        assert_eq!(s.pack.unwrap().wizard.is_some(), ok);
        assert_eq!(s.error.is_none(), ok);
    }
}

#[test]
fn broken_json_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(PACK_FILE), "{ nope").unwrap();
    assert!(status(dir.path()).error.unwrap().contains("damaged"));
}
