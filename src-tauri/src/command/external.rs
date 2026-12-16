//! Opening a session in a real terminal window (Windows Terminal) instead of 2O.

use std::process::Command;

use super::resolve::resolve_program;
use super::CommandSpec;

/// All popped-out sessions go to one Windows Terminal window named like this,
/// as tabs, so it can live on another monitor.
pub const WT_WINDOW: &str = "2O";

/// `;` separates commands on the wt command line; it must not reach it from data.
fn clean(s: &str) -> String {
    s.replace(';', " ")
}

pub fn wt_args(spec: &CommandSpec, title: &str) -> Vec<String> {
    let mut out: Vec<String> = ["-w", WT_WINDOW, "new-tab", "--title"]
        .map(String::from)
        .to_vec();
    out.push(clean(title));
    out.push("-d".into());
    out.push(spec.cwd.to_string_lossy().to_string());
    out.push(spec.program.to_string_lossy().to_string());
    out.extend(spec.args.iter().map(|a| clean(a)));
    out
}

/// Without Windows Terminal: a classic console window via `start`.
pub fn start_args(spec: &CommandSpec, title: &str) -> Vec<String> {
    let mut out: Vec<String> = vec!["/c".into(), "start".into(), clean(title)];
    out.push("/d".into());
    out.push(spec.cwd.to_string_lossy().to_string());
    out.push(spec.program.to_string_lossy().to_string());
    out.extend(spec.args.iter().cloned());
    out
}

/// Starts the program in its own terminal window; 2O does not track it afterwards.
pub fn open_external(spec: &CommandSpec, title: &str) -> Result<(), String> {
    let result = match resolve_program("wt") {
        Some(wt) => Command::new(wt).args(wt_args(spec, title)).spawn(),
        None => Command::new("cmd.exe")
            .args(start_args(spec, title))
            .current_dir(&spec.cwd)
            .spawn(),
    };
    result
        .map(|_| ())
        .map_err(|e| format!("Could not open a terminal window: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn spec() -> CommandSpec {
        CommandSpec {
            program: PathBuf::from(r"C:\bin\claude.exe"),
            args: vec!["--resume".into(), "a;b".into()],
            cwd: PathBuf::from(r"C:\Projekty\Party Games"),
        }
    }

    #[test]
    fn wt_opens_a_tab_in_the_2o_window() {
        assert_eq!(
            wt_args(&spec(), "Party Games; Claude"),
            [
                "-w",
                "2O",
                "new-tab",
                "--title",
                "Party Games  Claude",
                "-d",
                r"C:\Projekty\Party Games",
                r"C:\bin\claude.exe",
                "--resume",
                "a b"
            ]
        );
    }

    #[test]
    fn start_fallback_sets_folder_and_title() {
        let a = start_args(&spec(), "Claude");
        assert_eq!(
            &a[..5],
            ["/c", "start", "Claude", "/d", r"C:\Projekty\Party Games"]
        );
        assert_eq!(a[5], r"C:\bin\claude.exe");
    }
}
