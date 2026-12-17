//! `overture-orchestra.exe --check-plan <file> [--config <config.json>]`: checks a plan file
//! the same way the board does, without the GUI. The orchestrator runs it after writing a plan.

use std::io::Write;
use std::path::Path;

use super::load::{load_plan, plan_slug};
use super::{check_plan, check_providers, check_skills};
use crate::config::defaults::default_agents;
use crate::config::{store, AgentProfile, Provider};

pub const FLAG: &str = "--check-plan";

/// None = another mode; Some(exit code): 0 = no errors, 1 = errors, 2 = wrong arguments.
pub fn run(args: &[String], out: &mut dyn Write) -> Option<i32> {
    if args.get(1).map(String::as_str) != Some(FLAG) {
        return None;
    }
    let Some(file) = args.get(2).filter(|a| !a.starts_with("--")) else {
        let _ = writeln!(
            out,
            "Usage: {FLAG} <file>.plan.json [--config <config.json>]"
        );
        return Some(2);
    };
    let config = args
        .iter()
        .position(|a| a == "--config")
        .and_then(|i| args.get(i + 1));
    let (agents, disabled) = match config {
        Some(c) => {
            let cfg = store::load(Path::new(c)).0;
            (cfg.agents, cfg.disabled_providers)
        }
        None => (default_agents(), vec![]),
    };
    Some(report(Path::new(file), &agents, &disabled, out))
}

/// Prints `ERROR:` / `WARNING:` lines, then `OK: <n> steps` when there are no errors.
pub fn report(
    file: &Path,
    agents: &[AgentProfile],
    disabled: &[Provider],
    out: &mut dyn Write,
) -> i32 {
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let Some(slug) = plan_slug(&name) else {
        let _ = writeln!(
            out,
            "ERROR: the file must be named <slug>.plan.json, got \"{name}\""
        );
        return 1;
    };
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(out, "ERROR: cannot read {}: {e}", file.display());
            return 1;
        }
    };
    let mut plan = load_plan(&text, "", slug, &file.to_string_lossy());
    check_plan(&mut plan, agents);
    check_providers(&mut plan, agents, disabled);
    // `<repo>/.tasks/<slug>.plan.json` → skills of that repository and of the user.
    if let Some(repo) = file.parent().and_then(Path::parent) {
        let home = crate::skills::home_dir();
        check_skills(
            &mut plan,
            agents,
            &crate::skills::catalog(home.as_deref(), repo),
        );
    }
    for e in &plan.errors {
        let _ = writeln!(out, "ERROR: {e}");
    }
    for w in &plan.warnings {
        let _ = writeln!(out, "WARNING: {w}");
    }
    if !plan.errors.is_empty() {
        return 1;
    }
    let _ = writeln!(out, "OK: {} steps", plan.steps.len());
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> (Option<i32>, String) {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let mut out = Vec::new();
        let code = run(&args, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    fn fixture(name: &str) -> String {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
            .to_string_lossy()
            .to_string()
    }

    #[test]
    fn other_modes_and_bad_arguments() {
        assert_eq!(run_args(&["2o"]).0, None);
        assert_eq!(run_args(&["2o", "--statusline"]).0, None);
        let (code, text) = run_args(&["2o", FLAG]);
        assert_eq!(code, Some(2));
        assert!(text.starts_with("Usage:"));
    }

    #[test]
    fn valid_plan_is_ok() {
        let (code, text) = run_args(&["2o", FLAG, &fixture("valid.plan.json")]);
        assert_eq!((code, text.as_str()), (Some(0), "OK: 2 steps\n"));
    }

    #[test]
    fn broken_plan_lists_errors() {
        let (code, text) = run_args(&[
            "2o",
            FLAG,
            &fixture("broken.plan.json"),
            "--config",
            "C:/nope/config.json",
        ]);
        assert_eq!(code, Some(1));
        assert!(text.starts_with("ERROR: Invalid plan file:"), "{text}");
        let (code, text) = run_args(&["2o", FLAG, "C:/x/TODO-a.md"]);
        assert_eq!(code, Some(1));
        assert!(text.contains("must be named <slug>.plan.json"));
    }
}
