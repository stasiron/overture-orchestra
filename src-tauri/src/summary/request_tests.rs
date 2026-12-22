use std::time::{Duration, Instant};

use super::*;
use crate::summary::fakes::{fixture, on, Fixture};
use crate::summary::SummaryState;

fn git(dir: &std::path::Path, args: &[&str]) {
    let mut a = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
    a.extend_from_slice(args);
    crate::git::run_git(dir, &a).unwrap();
}

fn wait_until_done(f: &Fixture, v: &SummaryView) {
    let start = Instant::now();
    while f.queue.view(&v.repo, &v.branch, &v.head_sha).state != SummaryState::Done {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "worker did not finish"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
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
    wait_until_done(&f, &v);
    let prompt = f.runs.lock().unwrap()[0].clone();
    assert!(prompt.contains("feat: add button") && prompt.contains("Polish"));
    let bad = SummaryRequest {
        branch: "nope".into(),
        ..req
    };
    assert!(request(&f.queue, &on(), p, &bad, false).is_err());
}

#[test]
fn commit_summary_is_kept_under_an_empty_branch() {
    let f = fixture();
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    git(p, &["init", "-q", "-b", "main"]);
    std::fs::write(p.join("a.txt"), "secret button\n").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "feat: first"]);
    let hash = crate::git::run_git(p, &["rev-parse", "HEAD"]).unwrap();
    let req = CommitSummaryRequest {
        project_id: "p".into(),
        hash: hash.clone(),
        ..Default::default()
    };
    let off = request_commit(&f.queue, &LocalModelConfig::default(), p, &req, false).unwrap();
    assert_eq!(off.state, SummaryState::None);
    let v = request_commit(&f.queue, &on(), p, &req, false).unwrap();
    assert_eq!(v.state, SummaryState::Pending);
    assert_eq!((v.branch.as_str(), &v.head_sha), ("", &hash));
    wait_until_done(&f, &v);
    let again = request_commit(&f.queue, &on(), p, &req, false).unwrap();
    assert_eq!(again.state, SummaryState::Done);
    let runs = f.runs.lock().unwrap();
    assert_eq!(runs.len(), 1);
    assert!(runs[0].contains("feat: first") && runs[0].contains("+secret button"));
    let title = f.sink.records.lock().unwrap()[0].title.clone();
    assert_eq!(title, format!("Summary: commit {}", &hash[..7]));

    let bad = CommitSummaryRequest {
        hash: "HEAD".into(),
        ..req
    };
    assert!(request_commit(&f.queue, &on(), p, &bad, false).is_err());
}
