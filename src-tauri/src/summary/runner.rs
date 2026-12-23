//! Runs the small model once: `ollama run <model> --verbose --hidethinking`, the prompt on stdin.
//!
//! Checked on 2026-12-21 in the source of `ollama run` (ollama v0.40.25, `cmd/cmd.go`, `api/types.go`;
//! Ollama is not installed on this computer): piped stdin becomes the prompt and turns the session
//! non-interactive; `--verbose` ("Show timings for response") prints `prompt eval count:    N token(s)`
//! and `eval count:           N token(s)` to stderr; `--hidethinking` keeps a thinking model's
//! reasoning out of stdout. `ollama run` pulls a model that is missing, so the model is looked up in
//! `ollama list` first: 2O never downloads without a click. Image paths in the prompt: `ollama.rs`.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::input::truncate_chars;
use super::ollama::{list_models, without_image_paths};
use crate::config::local_model::is_cloud_model;
use crate::config::model_names::is_downloaded;

pub const TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunOutput {
    /// As the model wrote it; `Work::run` cleans it.
    pub text: String,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

/// One answer of a local model; errors are short English text for the UI.
pub trait ModelRunner: Send + Sync {
    fn run(&self, command: &str, model: &str, prompt: &str) -> Result<RunOutput, String>;
}

pub struct OllamaRunner;

impl ModelRunner for OllamaRunner {
    fn run(&self, command: &str, model: &str, prompt: &str) -> Result<RunOutput, String> {
        if is_cloud_model(model) {
            return Err(format!(
                "Model {model} runs in the cloud; choose a local model"
            ));
        }
        let listed = list_models(command).unwrap_or_default();
        let names: Vec<String> = listed.into_iter().map(|m| m.name).collect();
        if !is_downloaded(model, &names) {
            return Err(format!("Model {model} is not downloaded"));
        }
        let args = ["run", model, "--verbose", "--hidethinking"];
        let (stdout, stderr) =
            run_with_timeout(command, &args, &without_image_paths(prompt), TIMEOUT)?;
        let (input_tokens, output_tokens) = parse_tokens(&stderr);
        Ok(RunOutput {
            text: stdout,
            input_tokens,
            output_tokens,
        })
    }
}

fn count_after(line: &str, label: &str) -> Option<u64> {
    let rest = line.trim().strip_prefix(label)?;
    rest.split_whitespace().next()?.parse().ok()
}

/// (prompt tokens, answer tokens) from the `--verbose` lines on stderr; `None` when not printed.
pub fn parse_tokens(stderr: &str) -> (Option<u64>, Option<u64>) {
    let plain = strip_ansi_escapes::strip_str(stderr);
    let (mut input, mut output) = (None, None);
    for line in plain.lines() {
        input = input.or_else(|| count_after(line, "prompt eval count:"));
        output = output.or_else(|| count_after(line, "eval count:"));
    }
    (input, output)
}

fn first_error_line(stderr: &str) -> String {
    let plain = strip_ansi_escapes::strip_str(stderr);
    let line = plain
        .lines()
        .map(str::trim)
        .rfind(|l| l.to_lowercase().starts_with("error"))
        .or_else(|| plain.lines().map(str::trim).rfind(|l| !l.is_empty()))
        .unwrap_or("no details");
    truncate_chars(line, 160)
}

fn reader<R: Read + Send + 'static>(mut r: R) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = r.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

/// (stdout, stderr) of `program args` fed `input` on stdin, without a console window.
/// Killed after `timeout`; a failed exit is an error with its last error line.
pub fn run_with_timeout(
    program: &str,
    args: &[&str],
    input: &str,
    timeout: Duration,
) -> Result<(String, String), String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Cannot start {program}: {e}"))?;
    let out = child.stdout.take().map(reader);
    let err = child.stderr.take().map(reader);
    if let Some(mut stdin) = child.stdin.take() {
        let input = input.to_string();
        // A program that exits without reading its input only loses the prompt.
        std::thread::spawn(move || {
            let _ = stdin.write_all(input.as_bytes());
        });
    }
    let start = Instant::now();
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => break status,
            None if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("No answer in {} s", timeout.as_secs()));
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    };
    let stdout = out.and_then(|h| h.join().ok()).unwrap_or_default();
    let stderr = err.and_then(|h| h.join().ok()).unwrap_or_default();
    if !status.success() {
        return Err(format!("{program} failed: {}", first_error_line(&stderr)));
    }
    Ok((stdout, stderr))
}

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
