use std::path::{Path, PathBuf};

/// Extensions Windows can start, from PATHEXT (lowercase, with the dot).
fn pathext() -> Vec<String> {
    std::env::var("PATHEXT")
        .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into())
        .split(';')
        .filter(|e| !e.is_empty())
        .map(|e| e.to_lowercase())
        .collect()
}

/// True when the file's extension is one of `exts` (e.g. ".cmd").
pub fn has_executable_ext(path: &Path, exts: &[String]) -> bool {
    path.extension()
        .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
        .is_some_and(|e| exts.contains(&e))
}

/// First candidate with a PATHEXT extension. npm puts an extensionless `sh`
/// script `claude` next to `claude.cmd`; that one cannot start on Windows.
pub fn pick_executable(candidates: Vec<PathBuf>, exts: &[String]) -> Option<PathBuf> {
    candidates.into_iter().find(|c| has_executable_ext(c, exts))
}

/// Resolves a program name or path the way the build uses it on this machine.
pub fn resolve_program(name: &str) -> Option<PathBuf> {
    let exts = pathext();
    let as_path = Path::new(name);
    if as_path.is_absolute() {
        return (as_path.is_file() && has_executable_ext(as_path, &exts))
            .then(|| as_path.to_path_buf());
    }
    let found = which::which_all(name).ok()?.collect();
    pick_executable(found, &exts)
}

/// The programs from `names` that cannot be started on this machine.
pub fn missing_programs(names: Vec<String>) -> Vec<String> {
    names
        .into_iter()
        .filter(|n| resolve_program(n).is_none())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exts() -> Vec<String> {
        vec![".exe".into(), ".cmd".into(), ".bat".into()]
    }

    #[test]
    fn skips_extensionless_npm_shell_script() {
        let found = vec![
            PathBuf::from(r"C:\npm\claude"),
            PathBuf::from(r"C:\npm\claude.cmd"),
            PathBuf::from(r"C:\bin\claude.exe"),
        ];
        assert_eq!(
            pick_executable(found, &exts()),
            Some(PathBuf::from(r"C:\npm\claude.cmd"))
        );
    }

    #[test]
    fn extension_match_is_case_insensitive() {
        assert!(has_executable_ext(Path::new("AGY.EXE"), &exts()));
        assert!(!has_executable_ext(Path::new("notes.txt"), &exts()));
    }

    #[test]
    fn nothing_executable_gives_none() {
        assert_eq!(
            pick_executable(vec![PathBuf::from("claude")], &exts()),
            None
        );
    }

    #[cfg(windows)]
    #[test]
    fn resolves_cmd_exe_on_windows() {
        let p = resolve_program("cmd").expect("cmd.exe is on PATH");
        assert!(has_executable_ext(&p, &exts()));
        let names = vec!["cmd".into(), "no-such-agent".into()];
        assert_eq!(missing_programs(names), ["no-such-agent"]);
    }
}
