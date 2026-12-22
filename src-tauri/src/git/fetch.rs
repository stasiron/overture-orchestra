//! `git fetch`: the only Git command 2O runs without a click. It updates `refs/remotes`, never files
//! or local branches, and fails instead of asking for a password.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::run::GitError;

const TIMEOUT: Duration = Duration::from_secs(60);

fn failed(stderr: impl Into<String>) -> GitError {
    GitError::Failed {
        args: "fetch".into(),
        stderr: stderr.into(),
    }
}

fn hidden(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null()).stdout(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Git talks to the server through child processes (`git-remote-https`, `ssh`); they must end too.
fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    let _ = hidden("taskkill")
        .args(["/T", "/F", "/PID", &child.id().to_string()])
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

pub fn fetch(repo: &Path) -> Result<(), GitError> {
    fetch_within(repo, TIMEOUT)
}

fn fetch_within(repo: &Path, timeout: Duration) -> Result<(), GitError> {
    let mut child = hidden("git")
        .args(["fetch", "--prune", "--no-recurse-submodules", "--quiet"])
        .current_dir(repo)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        // Empty: no password window from `core.askPass` or `SSH_ASKPASS` either.
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => GitError::NotFound,
            _ => GitError::Io(e.to_string()),
        })?;
    let stderr = child.stderr.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            String::from_utf8_lossy(&bytes).trim().to_string()
        })
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < timeout => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                kill_tree(&mut child);
                return Err(failed(format!("no answer in {} s", timeout.as_secs())));
            }
            Err(e) => {
                kill_tree(&mut child);
                return Err(GitError::Io(e.to_string()));
            }
        }
    };
    if status.success() {
        return Ok(());
    }
    let text = stderr.and_then(|h| h.join().ok()).unwrap_or_default();
    Err(failed(text))
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;
