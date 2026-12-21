use std::path::Path;

use super::input::*;
use crate::git::run_git;

fn git(dir: &Path, args: &[&str]) {
    let mut a = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
    a.extend_from_slice(args);
    run_git(dir, &a).unwrap();
}

#[test]
fn collects_commits_and_files_from_a_repo() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    git(p, &["init", "-q", "-b", "main"]);
    std::fs::write(p.join("a.txt"), "a").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "chore: base"]);
    git(p, &["checkout", "-q", "-b", "2o/x/step-1"]);
    std::fs::write(p.join("b.txt"), "b").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "feat: first"]);
    std::fs::write(p.join("c.txt"), "c").unwrap();
    git(p, &["add", "."]);
    git(p, &["commit", "-q", "-m", "feat: second"]);

    let i = collect(p, "main", "2o/x/step-1", "Step one", "Do it").unwrap();
    assert_eq!(i.commits, ["feat: first", "feat: second"]);
    let mut files = i.files.clone();
    files.sort();
    assert_eq!(files, ["b.txt", "c.txt"]);

    let prompt = build_prompt(&i, "Polish");
    assert!(prompt.contains("Polish") && prompt.contains("Step one"));
    assert!(prompt.contains("- feat: first") && prompt.contains("- c.txt"));
}

#[test]
fn unknown_branch_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    assert!(collect(d.path(), "main", "nope", "t", "t").is_err());
}

#[test]
fn long_input_is_cut_to_the_limit_and_keeps_commits() {
    let input = SummaryInput {
        step_title: "T".into(),
        step_task: "ą".repeat(20_000),
        commits: vec!["feat: keep me".into()],
        files: (0..200).map(|n| format!("f{n}.rs")).collect(),
    };
    let prompt = build_prompt(&input, "English");
    assert!(prompt.chars().count() <= MAX_PROMPT_CHARS);
    assert!(prompt.contains("feat: keep me"));
    assert!(prompt.contains("… and 140 more"));
}
