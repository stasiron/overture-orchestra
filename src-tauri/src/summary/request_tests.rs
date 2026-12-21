use std::time::{Duration, Instant};

use super::*;
use crate::summary::fakes::{fixture, on};

fn git(dir: &std::path::Path, args: &[&str]) {
    let mut a = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
    a.extend_from_slice(args);
    crate::git::run_git(dir, &a).unwrap();
}

#[test]
fn request_reads_git_and_the_worker_finishes() {
    let f = fixture();
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    git(p, &["init", "-q", "-b", "main"]);
    git(p, &["commit", "-q", "--allow-empty", "-m", "chore: base"]);
    git(p, &["checkout", "-q", "-b", "2o/x/step-1"]);
    git(
        p,
        &["commit", "-q", "--allow-empty", "-m", "feat: add button"],
    );
    let req = SummaryRequest {
        branch: "2o/x/step-1".into(),
        base: "main".into(),
        head_sha: "h1".into(),
        step_title: "Button".into(),
        ..Default::default()
    };
    let off = request(&f.queue, &LocalModelConfig::default(), p, &req, false).unwrap();
    assert_eq!(off.state, SummaryState::None);
    let v = request(&f.queue, &on(), p, &req, false).unwrap();
    assert_eq!(v.state, SummaryState::Pending);
    let start = Instant::now();
    while f.queue.view(&v.repo, &v.branch, "h1").state != SummaryState::Done {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "worker did not finish"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let prompt = f.runs.lock().unwrap()[0].clone();
    assert!(prompt.contains("feat: add button") && prompt.contains("Polish"));
    let bad = SummaryRequest {
        branch: "nope".into(),
        ..req
    };
    assert!(request(&f.queue, &on(), p, &bad, false).is_err());
}
