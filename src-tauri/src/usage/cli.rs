//! `overture-orchestra.exe --statusline <status dir>`: the status line command 2O gives
//! to the Claude Code sessions it starts. Claude Code runs it and shows what it prints.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::{line, parse, store};

pub const FLAG: &str = "--statusline";
pub const SETTINGS_FILE: &str = "claude-settings.json";
pub const STATUS_DIR: &str = "status";

/// Handles the status line mode; `false` means a normal app start.
pub fn run(
    args: &[String],
    session: Option<String>,
    stdin: &mut dyn Read,
    out: &mut dyn Write,
    now_ms: u64,
) -> bool {
    if args.get(1).map(String::as_str) != Some(FLAG) {
        return false;
    }
    let mut json = String::new();
    let _ = stdin.read_to_string(&mut json);
    let report = session.and_then(|s| parse(&json, &s, now_ms));
    if let (Some(r), Some(dir)) = (&report, args.get(2)) {
        // A failed write only means the 2O card shows older numbers.
        let _ = store::write(Path::new(dir), r);
    }
    let _ = writeln!(out, "{}", line(report.as_ref()));
    true
}

fn slashes(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Claude Code settings 2O passes with `--settings`: the status line and the signal hooks.
pub fn settings_json(exe: &Path, dir: &Path, signals: &Path) -> String {
    let command = format!("\"{}\" {FLAG} \"{}\"", slashes(exe), slashes(dir));
    serde_json::json!({
        "statusLine": { "type": "command", "command": command, "padding": 0 },
        "hooks": crate::signals::cli::hooks_json(exe, signals),
    })
    .to_string()
}

/// Writes the settings file and prepares the status folder; returns both paths.
pub fn prepare(data_dir: &Path, exe: &Path, now_ms: u64) -> Result<(PathBuf, PathBuf), String> {
    let dir = data_dir.join(STATUS_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    store::prune(&dir, now_ms);
    let signals = data_dir.join(crate::signals::DIR);
    std::fs::create_dir_all(&signals).map_err(|e| e.to_string())?;
    crate::signals::prune(&signals, now_ms);
    let settings = data_dir.join(SETTINGS_FILE);
    let json = settings_json(exe, &dir, &signals);
    std::fs::write(&settings, json).map_err(|e| e.to_string())?;
    Ok((settings, dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn normal_start_is_not_handled() {
        let mut out = Vec::new();
        assert!(!run(
            &args(&["2o.exe"]),
            None,
            &mut "".as_bytes(),
            &mut out,
            1
        ));
        assert!(out.is_empty());
    }

    #[test]
    fn statusline_writes_report_and_prints_line() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_string_lossy().to_string();
        let json = r#"{"session_id":"c","context_window":{"used_percentage":25}}"#;
        let mut out = Vec::new();
        let a = args(&["2o.exe", FLAG, &d]);
        assert!(run(
            &a,
            Some("s-1".into()),
            &mut json.as_bytes(),
            &mut out,
            9
        ));
        assert_eq!(
            String::from_utf8(out).unwrap().trim(),
            "2O · context 75% left"
        );
        assert_eq!(store::read(dir.path(), "s-1").unwrap().at_ms, 9);
    }

    #[test]
    fn without_a_2o_session_it_only_prints() {
        let mut out = Vec::new();
        let a = args(&["2o.exe", FLAG]);
        assert!(run(&a, None, &mut "{}".as_bytes(), &mut out, 1));
        assert_eq!(String::from_utf8(out).unwrap().trim(), "2O");
    }

    #[test]
    fn settings_point_at_this_exe() {
        let s = settings_json(
            Path::new(r"C:\A B\2o.exe"),
            Path::new(r"C:\data\status"),
            Path::new(r"C:\data\signals"),
        );
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(
            v["statusLine"]["command"],
            r#""C:/A B/2o.exe" --statusline "C:/data/status""#
        );
        assert!(v["hooks"]["Stop"].is_array());
        let dir = tempfile::tempdir().unwrap();
        let (file, status) = prepare(dir.path(), Path::new("x.exe"), 1).unwrap();
        assert!(file.is_file() && status.is_dir());
        assert!(dir.path().join(crate::signals::DIR).is_dir());
    }
}
