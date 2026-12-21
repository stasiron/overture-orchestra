use std::time::{Duration, Instant};

use super::*;

/// The lines `api.Metrics.Summary()` prints with `--verbose` (ollama v0.40.25, `api/types.go`).
const VERBOSE: &str = "total duration:       2.1s\n\
load duration:        31ms\n\
prompt eval count:    412 token(s)\n\
prompt eval duration: 180ms\n\
prompt eval rate:     2288.89 tokens/s\n\
eval count:           57 token(s)\n\
eval duration:        1.8s\n\
eval rate:            31.67 tokens/s\n";

#[test]
fn tokens_from_verbose_lines() {
    assert_eq!(parse_tokens(VERBOSE), (Some(412), Some(57)));
    let spinner = format!("\u{1b}[?25l\u{1b}[2K\u{1b}[1G{VERBOSE}");
    assert_eq!(parse_tokens(&spinner), (Some(412), Some(57)));
    assert_eq!(parse_tokens(""), (None, None));
    assert_eq!(parse_tokens("eval count: many token(s)"), (None, None));
}

#[test]
fn output_is_plain_one_line_and_short() {
    let raw = "\u{1b}[1mGałąź\u{1b}[0m dodaje\n\n  przycisk.  \n";
    assert_eq!(clean_output(raw), "Gałąź dodaje przycisk.");
    let long = "słowo ".repeat(200);
    let cut = clean_output(&long);
    assert_eq!(cut.chars().count(), MAX_SUMMARY_CHARS);
    assert!(cut.ends_with('…'));
    assert_eq!(clean_output(" \n "), "");
}

#[cfg(windows)]
fn slow() -> (&'static str, Vec<&'static str>) {
    ("ping", vec!["-n", "30", "127.0.0.1"])
}
#[cfg(not(windows))]
fn slow() -> (&'static str, Vec<&'static str>) {
    ("sleep", vec!["30"])
}

#[test]
fn slow_program_is_killed_at_the_limit() {
    let (program, args) = slow();
    let start = Instant::now();
    let err = run_with_timeout(program, &args, "", Duration::from_millis(300)).unwrap_err();
    assert!(err.starts_with("No answer in"), "{err}");
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn prompt_goes_to_stdin() {
    #[cfg(windows)]
    let (program, args) = ("findstr", vec!["/R", "."]);
    #[cfg(not(windows))]
    let (program, args) = ("cat", vec![]);
    let (out, _) = run_with_timeout(program, &args, "hello prompt\n", TIMEOUT).unwrap();
    assert!(out.contains("hello prompt"), "{out}");
}

#[test]
fn missing_program_and_missing_model_are_errors() {
    let err = run_with_timeout("definitely-not-ollama-xyz", &[], "", TIMEOUT).unwrap_err();
    assert!(err.starts_with("Cannot start"), "{err}");
    let err = OllamaRunner
        .run("definitely-not-ollama-xyz", "m:1b", "p")
        .unwrap_err();
    assert_eq!(err, "Model m:1b is not downloaded");
}
