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

fn output(cwd: &Path, args: &[&str]) -> Result<std::process::Output, GitError> {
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
    cmd.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => GitError::NotFound,
        _ => GitError::Io(e.to_string()),
    })
}

/// Runs `git <args>` in `cwd` without a console window; returns trimmed stdout.
pub fn run_git(cwd: &Path, args: &[&str]) -> Result<String, GitError> {
    let (code, stdout, stderr) = run_git_status(cwd, args)?;
    if code == 0 {
        Ok(stdout.trim().to_string())
    } else {
        Err(GitError::Failed {
            args: args.join(" "),
            stderr: stderr.trim().to_string(),
        })
    }
}

/// Like `run_git`, for commands whose exit code means something (`merge-tree`, `merge-base --is-ancestor`):
/// (exit code, stdout, stderr), untrimmed.
pub fn run_git_status(cwd: &Path, args: &[&str]) -> Result<(i32, String, String), GitError> {
    let out = output(cwd, args)?;
    Ok((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// `gh` in the repository folder, without prompts or a console window.
pub fn gh(repo: &Path) -> Command {
    let mut cmd = Command::new("gh");
    cmd.current_dir(repo)
        .stdin(Stdio::null())
        .env("GH_PROMPT_DISABLED", "1");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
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
        let (code, _, err) = run_git_status(dir.path(), &["rev-parse", "HEAD"]).unwrap();
        assert_ne!(code, 0);
        assert!(!err.is_empty());
    }
}
