use std::path::{Path, PathBuf};

use super::*;
use crate::config::defaults::default_agents;

fn agent(id: &str) -> AgentProfile {
    default_agents()
        .into_iter()
        .find(|a| a.id == id)
        .expect("default agent")
}

fn exe(name: &str) -> Option<PathBuf> {
    Some(PathBuf::from(format!(r"C:\bin\{name}.exe")))
}

fn vars(prompt: Option<&str>, file: Option<&str>) -> Vars {
    Vars {
        prompt: prompt.map(String::from),
        file: file.map(String::from),
        effort: None,
    }
}

#[test]
fn substitutes_sanitized_prompt() {
    let s = build_with(
        &agent("claude-sonnet"),
        &vars(Some("fix\n\"it\""), None),
        Path::new("C:/p"),
        &exe,
    )
    .unwrap();
    assert_eq!(s.program, PathBuf::from(r"C:\bin\claude.exe"));
    assert_eq!(
        s.args,
        ["--model", "sonnet", "--effort", "medium", "fix it"]
    );
    assert_eq!(s.cwd, PathBuf::from("C:/p"));
}

#[test]
fn drops_prompt_argument_without_prompt() {
    let s = build_with(
        &agent("claude-sonnet"),
        &vars(None, None),
        Path::new("."),
        &exe,
    )
    .unwrap();
    assert_eq!(s.args, ["--model", "sonnet", "--effort", "medium"]);
}

#[test]
fn drops_flag_before_missing_prompt() {
    let s = build_with(
        &agent("gemini-neon"),
        &vars(Some("  \n"), None),
        Path::new("."),
        &exe,
    )
    .unwrap();
    assert_eq!(s.args, ["--model", "gemini-4-neon-medium"]);
}

#[test]
fn appends_instruction_file_args() {
    let s = build_with(
        &agent("claude-opus"),
        &vars(None, Some(r"C:\t\orch.md")),
        Path::new("."),
        &exe,
    )
    .unwrap();
    assert_eq!(
        s.args,
        [
            "--model",
            "opus",
            "--effort",
            "high",
            "--append-system-prompt-file",
            r"C:\t\orch.md"
        ]
    );
}

#[test]
fn file_is_ignored_when_profile_has_no_instruction_args() {
    let s = build_with(
        &agent("gemini-neon"),
        &vars(Some("go"), Some("x.md")),
        Path::new("."),
        &exe,
    )
    .unwrap();
    assert_eq!(s.args, ["--model", "gemini-4-neon-medium", "-i", "go"]);
}

#[test]
fn cmd_scripts_run_through_cmd_exe() {
    let npm = |_: &str| Some(PathBuf::from(r"C:\npm\claude.cmd"));
    let s = build_with(
        &agent("claude-sonnet"),
        &vars(Some("hi there"), None),
        Path::new("."),
        &npm,
    )
    .unwrap();
    let shell = s
        .program
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_lowercase();
    assert_eq!(shell, "cmd.exe");
    assert_eq!(
        s.args,
        [
            "/d",
            "/s",
            "/c",
            "call",
            r"C:\npm\claude.cmd",
            "--model",
            "sonnet",
            "--effort",
            "medium",
            "hi there"
        ]
    );
}

#[test]
fn missing_program_is_not_found() {
    let none = |_: &str| None;
    let err = build_with(
        &agent("gemini-neon"),
        &Vars::default(),
        Path::new("."),
        &none,
    )
    .unwrap_err();
    assert_eq!(err, CommandError::NotFound("agy".into()));
    assert_eq!(err.to_string(), "Program not found: agy");
}
