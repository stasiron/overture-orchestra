//! The robot's questions in the queue, without Ollama.

use super::buddy::{prepare, BuddyPlace, BuddyRequest};
use super::buddy_reply::split_place;
use super::fakes::{fixture, on};
use super::input::MAX_PROMPT_CHARS;
use super::SummaryState;
use crate::config::defaults::default_config;
use crate::config::learning::Style;
use crate::config::AppConfig;

fn config() -> AppConfig {
    let mut cfg = default_config();
    cfg.local_model = on();
    cfg
}

fn request(question: &str, terminal: Option<&str>) -> BuddyRequest {
    BuddyRequest {
        id: "bit1".into(),
        project_id: "p".into(),
        question: question.into(),
        places: vec![BuddyPlace {
            id: "tab.git".into(),
            about: "Git\nchanges".into(),
        }],
        terminal: terminal.map(Into::into),
    }
}

fn error(cfg: &AppConfig, host: Option<&str>, question: &str) -> String {
    prepare(cfg, host, &request(question, None))
        .map(|_| ())
        .unwrap_err()
}

#[test]
fn nothing_runs_without_a_local_model_on_this_computer() {
    let cfg = config();
    assert_eq!(error(&default_config(), None, "x"), "Local model is off");
    assert!(error(&cfg, Some("10.0.0.2:11434"), "x").contains("OLLAMA_HOST"));
    assert!(prepare(&cfg, Some("127.0.0.1:11434"), &request("x", None)).is_ok());
    let mut cloud = config();
    cloud.learning.model = "gpt-oss:120b-cloud".into();
    assert!(error(&cloud, None, "x").contains("in the cloud"));
    assert_eq!(error(&cfg, None, " \n"), "Write a question first");
    assert!(error(&cfg, None, &"ż".repeat(1501)).starts_with("The question is too long"));
}

#[test]
fn prompt_has_style_places_and_the_end_of_the_terminal() {
    let mut cfg = config();
    let job = prepare(&cfg, None, &request("Co to?", Some("npm test\n12 passed"))).unwrap();
    assert_eq!(job.model, "llama3.2:3b");
    assert_eq!(job.places, ["tab.git"]);
    let p = &job.prompt;
    assert!(p.contains("tab.git: Git changes\n") && p.contains("very short sentences"));
    assert!(
        p.contains("12 passed\n--- end of terminal") && p.ends_with("Question: Co to?\nAnswer:")
    );

    cfg.learning.style = Style::Normal;
    cfg.learning.model = " qwen3:14b ".into();
    let mut req = request("Co to?", None);
    req.places.clear();
    let job = prepare(&cfg, None, &req).unwrap();
    assert_eq!(job.model, "qwen3:14b");
    assert!(job.prompt.contains("need no explanation"));
    assert!(!job.prompt.contains("PLACE:") && !job.prompt.contains("terminal text"));
}

#[test]
fn the_longest_prompt_fits() {
    let raw = format!("{}koniec", "ł ".repeat(9000));
    let mut req = request(&"ż".repeat(1500), Some(&raw));
    req.places = (0..100)
        .map(|i| BuddyPlace {
            id: format!("place.{i}"),
            about: "ą".repeat(900),
        })
        .collect();
    let job = prepare(&config(), None, &req).unwrap();
    assert!(job.prompt.chars().count() <= MAX_PROMPT_CHARS);
    assert!(!job.places.is_empty() && job.places.len() < 100);
    // A place left out of the prompt is not accepted.
    assert_eq!(split_place("a\nPLACE: place.99", &job.places).1, None);
}

#[test]
fn only_a_listed_place_is_taken_and_the_line_goes() {
    let ids = ["tab.git".to_string(), "new-terminal".to_string()];
    let split = |raw: &str| split_place(raw, &ids);
    let git = Some("tab.git".to_string());
    assert_eq!(
        split("Tutaj.\n\nPLACE: tab.git\n"),
        ("Tutaj.".into(), git.clone())
    );
    assert_eq!(
        split("A\n**Place:** `tab.git`.\nB"),
        ("A\nB".into(), git.clone())
    );
    assert_eq!(
        split("A\nPLACE: rm -rf\nPLACE: <tab.git>"),
        ("A".into(), git)
    );
    assert_eq!(split("A\nPLACE: nowhere"), ("A".into(), None));
    assert_eq!(split("żółć: PLACE"), ("żółć: PLACE".into(), None));
}

#[test]
fn the_answer_carries_its_place_and_history_only_tokens() {
    let f = fixture();
    let ask = |job| {
        f.queue.enqueue_answer(job);
        f.queue.run_next();
        f.sink.answers.lock().unwrap().pop().unwrap()
    };
    let mut job = prepare(&config(), None, &request("sekret", None)).unwrap();
    job.places = vec!["tab.git".into()];
    let done = ask(job);
    assert_eq!(done.state, SummaryState::Done);
    assert_eq!(done.text.as_deref(), Some("llama3.2:3b\nsays hi"));
    assert_eq!(done.place, None, "the fake model names no place");
    let records = f.sink.records.lock().unwrap();
    assert_eq!(records[0].title, "Buddy chat");
    assert!(!serde_json::to_string(&records[0])
        .unwrap()
        .contains("sekret"));
}
