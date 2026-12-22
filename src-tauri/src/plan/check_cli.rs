//! `overture-orchestra.exe --check-plan <file> [--config <config.json>]`: checks a plan file
//! the same way the board does, without the GUI. The orchestrator runs it after writing a plan.

use std::io::Write;
use std::path::Path;

use super::load::{load_plan, plan_slug};
use super::{check_plan, check_skills, check_switches};
use crate::config::defaults::default_config;
use crate::config::{store, AppConfig};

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
    let cfg = config.map_or_else(default_config, |c| store::load(Path::new(c)).0);
    Some(report(Path::new(file), &cfg, out))
}

/// Prints `ERROR:` / `WARNING:` lines, then `OK: <n> steps` when there are no errors.
pub fn report(file: &Path, cfg: &AppConfig, out: &mut dyn Write) -> i32 {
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
    check_plan(&mut plan, &cfg.agents);
    check_switches(&mut plan, cfg);
    // `<repo>/.tasks/<slug>.plan.json` → skills of that repository and of the user.
    if let Some(repo) = file.parent().and_then(Path::parent) {
        let home = crate::skills::home_dir();
        check_skills(
            &mut plan,
            &cfg.agents,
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
    fn switched_off_model_in_the_config_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let (plan, config) = (dir.path().join("a.plan.json"), dir.path().join("c.json"));
        let text = r#"{"version":1,"title":"t","steps":[
            {"id":1,"title":"s","task":"t","agent":"claude-opus","dependsOn":[],"files":["a"]}]}"#;
        std::fs::write(&plan, text).unwrap();
        let mut c = default_config();
        c.agents
            .iter_mut()
            .for_each(|a| a.enabled = a.id != "claude-opus");
        std::fs::write(&config, serde_json::to_string(&c).unwrap()).unwrap();
        let (plan, config) = (plan.to_string_lossy(), config.to_string_lossy());
        let (code, text) = run_args(&["2o", FLAG, &plan, "--config", &config]);
        assert_eq!(code, Some(1));
        let error = "ERROR: Step 1: Agent \"Claude Opus\" is turned off in Settings → Agents\n";
        assert!(text.starts_with(error), "{text}");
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
