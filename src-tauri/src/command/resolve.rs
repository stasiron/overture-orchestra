use std::ffi::{OsStr, OsString};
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
    let find = || pick_executable(which::which_all(name).ok()?.collect(), &exts);
    find().or_else(|| refresh_path().then(find).flatten())
}

/// `current` plus the folders only `saved` has; None when there are none.
fn added_folders(current: &OsStr, saved: &OsStr) -> Option<OsString> {
    let mut all: Vec<PathBuf> = std::env::split_paths(current).collect();
    let before = all.len();
    for folder in std::env::split_paths(saved) {
        if !folder.as_os_str().is_empty() && !all.contains(&folder) {
            all.push(folder);
        }
    }
    (all.len() > before)
        .then(|| std::env::join_paths(all).ok())
        .flatten()
}

/// Adds the folders that installers put in the PATH saved in Windows after 2O started, so also
/// `git`, `gh` and `ollama` start without a restart. True when there was something new.
fn refresh_path() -> bool {
    // portable-pty reads the saved PATH from the registry for every new terminal.
    let fresh = portable_pty::CommandBuilder::new("");
    let current = std::env::var_os("PATH").unwrap_or_default();
    let added = fresh
        .get_env("PATH")
        .and_then(|saved| added_folders(&current, saved));
    if let Some(path) = &added {
        std::env::set_var("PATH", path);
    }
    added.is_some()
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

    #[test]
    fn adds_only_new_folders_at_the_end() {
        let join = |dirs: &[&str]| std::env::join_paths(dirs).unwrap();
        let current = join(&["own", "git"]);
        assert_eq!(
            added_folders(&current, &join(&["git", "agy", "", "agy"])),
            Some(join(&["own", "git", "agy"]))
        );
        assert_eq!(added_folders(&current, &join(&["git"])), None);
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
