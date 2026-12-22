use std::path::{Path, PathBuf};

use super::resolve::resolve_program;
use super::sanitize::sanitize_prompt;
use crate::config::AgentProfile;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Vars {
    pub prompt: Option<String>,
    pub file: Option<String>,
    /// None = the profile's default effort (`active_default`).
    pub effort: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CommandSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CommandError {
    #[error("Program not found: {0}")]
    NotFound(String),
    #[error("Agent {agent} has no effort level \"{effort}\"")]
    UnknownEffort { agent: String, effort: String },
    /// The model or the level is switched off in Settings; the text says which.
    #[error("{0}")]
    SwitchedOff(String),
}

pub fn build(p: &AgentProfile, v: &Vars, cwd: &Path) -> Result<CommandSpec, CommandError> {
    build_with(p, v, cwd, &resolve_program)
}

pub fn build_with(
    p: &AgentProfile,
    v: &Vars,
    cwd: &Path,
    resolve: &dyn Fn(&str) -> Option<PathBuf>,
) -> Result<CommandSpec, CommandError> {
    if let Some(why) = p.switched_off(v.effort.as_deref()) {
        return Err(CommandError::SwitchedOff(why));
    }
    let program = resolve(&p.command).ok_or_else(|| CommandError::NotFound(p.command.clone()))?;
    let prompt = v
        .prompt
        .as_deref()
        .map(sanitize_prompt)
        .filter(|s| !s.is_empty());
    let effort = v.effort.clone().or_else(|| p.active_default());
    if let Some(e) = &effort {
        if !p.efforts.is_empty() && !p.efforts.contains(e) {
            return Err(CommandError::UnknownEffort {
                agent: p.id.clone(),
                effort: e.clone(),
            });
        }
    }
    // Model and effort first, so a prompt that mentions "{effort}" stays as written.
    let args = fill(&p.args, "{model}", p.model.as_deref());
    let args = fill(&args, "{effort}", effort.as_deref());
    let mut args = fill(&args, "{prompt}", prompt.as_deref());
    if let (Some(file), Some(extra)) = (&v.file, &p.instructions_args) {
        args.extend(extra.iter().map(|a| a.replace("{file}", file)));
    }
    Ok(wrap_batch(program, args, cwd.to_path_buf()))
}

/// Substitutes `key`. Without a value the argument is dropped, together with a flag
/// right before it (`-i {prompt}` → nothing), so no option is left without a value.
/// `--` is not a flag: it hands the rest to a wrapped program and stays.
fn fill(args: &[String], key: &str, value: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(args.len());
    for a in args {
        if !a.contains(key) {
            out.push(a.clone());
            continue;
        }
        match value {
            Some(v) => out.push(a.replace(key, v)),
            None => {
                if out
                    .last()
                    .is_some_and(|prev| prev.starts_with('-') && prev != "--")
                {
                    out.pop();
                }
            }
        }
    }
    out
}

/// `.cmd`/`.bat` cannot be started directly; they run through cmd.exe. `call` keeps
/// cmd from stripping quotes when the script path itself has to be quoted.
fn wrap_batch(program: PathBuf, args: Vec<String>, cwd: PathBuf) -> CommandSpec {
    let ext = program
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase());
    if !matches!(ext.as_deref(), Some("cmd" | "bat")) {
        return CommandSpec { program, args, cwd };
    }
    let shell = std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into());
    let mut wrapped: Vec<String> = ["/d", "/s", "/c", "call"].map(String::from).to_vec();
    wrapped.push(program.to_string_lossy().to_string());
    wrapped.extend(args);
    CommandSpec {
        program: PathBuf::from(shell),
        args: wrapped,
        cwd,
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "effort_tests.rs"]
mod effort_tests;
