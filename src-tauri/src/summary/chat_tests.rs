//! Chat from the UI's request to the prompt, on a real temporary repository.

use super::chat::{send, ChatRequest};
use super::chat_context::{material, project_text, Sources, MAX_MATERIAL};
use super::fakes::{fixture, on};
use crate::config::{defaults::default_config, AppConfig, Project};
use crate::git::run_git;
use crate::git::snapshot::SnapshotCache;

const PLAN: &str = r#"{"version":1,"title":"Login","status":"ready","targetBranch":"main","steps":[
    {"id":1,"title":"Form","task":"a","agent":"x","dependsOn":[],"files":["a"],"done":true},
    {"id":2,"title":"Button","task":"b","agent":"x","dependsOn":[1],"files":["b"]},
    {"id":3,"title":"Docs","task":"c","agent":"x","dependsOn":[2],"files":["c"]}]}"#;

fn git(cfg: &AppConfig, args: &[&str]) -> String {
    let mut a = vec!["-c", "user.name=Ola", "-c", "user.email=t@example.com"];
    a.extend_from_slice(args);
    run_git(std::path::Path::new(&cfg.projects[0].path), &a).unwrap()
}

/// `main` with a plan, and the unmerged branch `feat/x` with one commit more.
fn project() -> (tempfile::TempDir, AppConfig) {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = default_config();
    cfg.local_model = on();
    cfg.projects.push(Project {
        id: "p1".into(),
        name: "Party Games".into(),
        path: dir.path().to_string_lossy().into(),
        color: "#fff".into(),
        github_enabled: false,
        trust_agy_worktrees: None,
        hide_ai: false,
        auto_fetch: true,
        learning: true,
    });
    std::fs::create_dir_all(dir.path().join(".tasks")).unwrap();
    std::fs::write(dir.path().join(".tasks/login.plan.json"), PLAN).unwrap();
    git(&cfg, &["init", "-q", "-b", "main"]);
    git(&cfg, &["add", "."]);
    git(&cfg, &["commit", "-q", "-m", "chore: plan"]);
    git(&cfg, &["checkout", "-q", "-b", "feat/x"]);
    std::fs::write(dir.path().join("a.txt"), "żółty przycisk\n").unwrap();
    git(&cfg, &["add", "."]);
    git(&cfg, &["commit", "-q", "-m", "feat: button"]);
    (dir, cfg)
}

/// What the UI sends (the JSON of `ChatRequest` in `types-local.ts`).
fn request(topic: serde_json::Value) -> ChatRequest {
    serde_json::from_value(serde_json::json!({
        "id": "q1", "projectId": "p1", "repo": "", "topic": topic,
        "messages": [{ "role": "bot", "text": "Hej" }, { "role": "user", "text": "Co nowego?" }],
    }))
    .unwrap()
}

fn read(cfg: &AppConfig, topic: serde_json::Value) -> Result<String, String> {
    let src = Sources {
        cfg,
        records: &[],
        cache: &SnapshotCache::default(),
        now_ms: crate::pty::now_ms(),
    };
    let text = material(&src, &request(topic));
    assert!(text.as_ref().map_or(0, |t| t.chars().count()) <= MAX_MATERIAL);
    text
}

#[test]
fn project_material_has_branches_commits_and_plan_steps() {
    let (_dir, cfg) = project();
    let topic = serde_json::json!({ "kind": "project" });
    let m = read(&cfg, topic).unwrap();
    assert!(
        m.contains("Project: Party Games\nMain branch: main\n"),
        "{m}"
    );
    assert!(m.contains("- feat/x (current): not merged into main, 1 ahead, 0 behind"));
    assert!(m.contains("- feat: button (Ola, 0 min ago)") && m.contains("- chore: plan (Ola"));
    assert!(m.contains("- Plan \"Login\" (ready): 1 of 3 done\n- step 2 \"Button\": not done\n"));
    assert!(m.contains("- step 3 \"Docs\": waits for other steps"));
}

#[test]
fn a_big_project_fits_with_something_of_every_section() {
    let many = |what: &str| -> Vec<String> {
        (0..90)
            .map(|n| format!("{what} {n} {}", "ż".repeat(200)))
            .collect()
    };
    let text = project_text(
        "Project: P\n",
        &many("branch"),
        &many("commit"),
        &many("plan"),
    );
    let size = text.chars().count();
    assert!(size <= MAX_MATERIAL && size > MAX_MATERIAL - 500, "{size}");
    for first in ["- branch 0 ", "- commit 0 ", "- plan 0 "] {
        assert!(text.contains(first), "{first}");
    }
    assert_eq!(text.matches(" more\n").count(), 3);
}

#[test]
fn commit_and_terminal_material() {
    let (_dir, cfg) = project();
    let hash = git(&cfg, &["rev-parse", "HEAD"]);
    let commit = |hash: &str| serde_json::json!({ "kind": "commit", "hash": hash });
    let m = read(&cfg, commit(&hash)).unwrap();
    assert!(m.starts_with("One git commit.\nTitle: feat: button") && m.contains("+żółty"));
    assert!(read(&cfg, commit("HEAD")).is_err());

    let text = format!("\u{1b}[1m{}\nBUILD FAILED", "ł\n".repeat(9000));
    let topic = serde_json::json!({ "kind": "terminal", "title": "npm\ntest", "text": text });
    let m = read(&cfg, topic).unwrap();
    assert!(m.starts_with("The end of a terminal's text: npm test\n…"));
    assert!(m.ends_with("BUILD FAILED"));
}

#[test]
fn a_question_is_queued_only_with_the_model_on() {
    let (_dir, mut cfg) = project();
    let f = fixture();
    let ask = |cfg: &AppConfig| {
        let src = Sources {
            cfg,
            records: &[],
            cache: &SnapshotCache::default(),
            now_ms: 0,
        };
        send(
            &f.queue,
            &src,
            &request(serde_json::json!({ "kind": "project" })),
        )
    };
    assert_eq!(ask(&cfg).unwrap().id, "q1");
    let start = std::time::Instant::now();
    while f.sink.answers.lock().unwrap().len() < 2 {
        assert!(start.elapsed().as_secs() < 10, "worker did not finish");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let prompt = f.runs.lock().unwrap()[0].clone();
    assert!(prompt.contains("Party Games") && prompt.contains("You: Hej\n\nQuestion: Co nowego?"));
    cfg.local_model.enabled = false;
    assert_eq!(ask(&cfg).unwrap_err(), "Local model is off");
}
