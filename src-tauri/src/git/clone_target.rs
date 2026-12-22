//! The empty folder a `git clone` will fill: the only folder 2O creates for a project.

use std::fs;
use std::path::{Path, PathBuf};

/// Windows keeps these names for devices, with or without an extension.
fn reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).to_ascii_lowercase();
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!(chars.next(), Some('0'..='9' | '¹' | '²' | '³')) && chars.next().is_none()
        })
    };
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") || numbered("com") || numbered("lpt")
}

fn check_name(name: &str) -> Result<(), String> {
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, '.' | '_' | '-');
    // A trailing dot is dropped by Windows; ".git" would be read as the parent's repository.
    if name.is_empty()
        || !name.chars().all(allowed)
        || name.contains("..")
        || name.ends_with('.')
        || name.eq_ignore_ascii_case(".git")
        || reserved(name)
    {
        return Err(format!("Invalid folder name: {name}"));
    }
    Ok(())
}

/// Creates `<parent>/<name>` unless it is already there and empty; `true` = created now.
fn prepare(parent: &str, name: &str) -> Result<(PathBuf, bool), String> {
    check_name(name)?;
    let parent = Path::new(parent);
    if !parent.is_absolute() || !parent.is_dir() {
        return Err(format!("Folder does not exist: {}", parent.display()));
    }
    let target = parent.join(name);
    let shown = target.display().to_string();
    match fs::create_dir(&target) {
        Ok(()) => Ok((target, true)),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let mut entries =
                fs::read_dir(&target).map_err(|e| format!("Cannot use {shown}: {e}"))?;
            if entries.next().is_some() {
                return Err(format!("Folder is not empty: {shown}"));
            }
            Ok((target, false))
        }
        Err(e) => Err(format!("Could not create {shown}: {e}")),
    }
}

/// Prepares the folder and hands it to `add`. When `add` fails, removes only a folder created here.
pub fn clone_target<T>(
    parent: &str,
    name: &str,
    add: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    let (target, created) = prepare(parent, name)?;
    let result = add(&target.to_string_lossy());
    if result.is_err() && created {
        // Not recursive: whatever appeared in it meanwhile stays.
        let _ = fs::remove_dir(&target);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(parent: &Path, name: &str) -> Result<String, String> {
        clone_target(&parent.to_string_lossy(), name, |p| Ok(p.to_string()))
    }

    #[test]
    fn creates_an_empty_folder_or_takes_an_empty_one() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["zażółć-1.0_x", "console", "com10", ".github"] {
            let path = run(tmp.path(), name).unwrap();
            assert_eq!(Path::new(&path), tmp.path().join(name));
            assert_eq!(fs::read_dir(&path).unwrap().count(), 0);
            assert!(run(tmp.path(), name).is_ok());
        }
    }

    #[test]
    fn rejects_bad_names_and_parents() {
        let tmp = tempfile::tempdir().unwrap();
        let bad = [
            "", ".", "..", "a..b", "../x", "a/b", "a\\b", "c:", "a b", "x.", ".GIT", "con", "CON",
            "nul.txt", "Com1", "lpt9", "x';calc",
        ];
        for name in bad {
            assert!(run(tmp.path(), name).is_err(), "{name}");
        }
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
        assert!(run(&tmp.path().join("missing"), "x").is_err());
        assert!(run(Path::new("."), "x").is_err());
    }

    #[test]
    fn a_folder_with_content_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("taken");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("keep.txt"), "mine").unwrap();
        fs::write(tmp.path().join("file"), "").unwrap();
        assert!(run(tmp.path(), "taken").unwrap_err().contains("not empty"));
        assert!(run(tmp.path(), "file").is_err());
        assert_eq!(fs::read_to_string(dir.join("keep.txt")).unwrap(), "mine");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    }

    #[test]
    fn failed_add_removes_only_its_own_empty_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let parent = tmp.path().to_string_lossy().to_string();
        let fail = |_: &str| Err::<(), _>("no".to_string());
        assert_eq!(clone_target(&parent, "new", fail), Err("no".into()));
        assert!(!tmp.path().join("new").exists());
        fs::create_dir(tmp.path().join("old")).unwrap();
        assert!(clone_target(&parent, "old", fail).is_err());
        assert!(tmp.path().join("old").is_dir());
        let filled = |p: &str| {
            fs::write(Path::new(p).join("a"), "").unwrap();
            Err::<(), _>("no".to_string())
        };
        assert!(clone_target(&parent, "busy", filled).is_err());
        assert!(tmp.path().join("busy").join("a").exists());
    }
}
