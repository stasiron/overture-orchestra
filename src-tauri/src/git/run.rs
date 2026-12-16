use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum GitError {
    #[error("Git is not installed or not in PATH")]
    NotFound,
    #[error("git {args} failed: {stderr}")]
    Failed { args: String, stderr: String },
    #[error("Could not run git: {0}")]
    Io(String),
}

/// Runs `git <args>` in `cwd` without a console window; returns trimmed stdout.
pub fn run_git(cwd: &Path, args: &[&str]) -> Result<String, GitError> {
    let mut cmd = Command::new("git");
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .env("GIT_TERMINAL_PROMPT", "0");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => GitError::NotFound,
        _ => GitError::Io(e.to_string()),
    })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(GitError::Failed {
            args: args.join(" "),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_and_failure() {
        let dir = tempfile::tempdir().unwrap();
        assert!(run_git(dir.path(), &["--version"])
            .unwrap()
            .starts_with("git version"));
        let e = run_git(dir.path(), &["rev-parse", "HEAD"]).unwrap_err();
        assert!(matches!(e, GitError::Failed { ref args, .. } if args == "rev-parse HEAD"));
    }
}
