//! Fixing a branch's conflict with its base in an agent session: which folder, and what to ask.

use std::path::{Path, PathBuf};

use super::run::{run_git, GitError};
use super::worktrees::WorktreeInfo;

/// One line (Enter would send it); the human reads it and presses Enter.
pub fn fix_prompt(branch: &str, base: &str, files: &[String]) -> String {
    let files: Vec<String> = files.iter().map(|f| format!("`{f}`")).collect();
    format!(
        "Scal gałąź `{base}` do `{branch}` (jesteś w jej folderze) i rozwiąż konflikty w: {}. \
         Zachowaj sens zmian obu stron, uruchom testy projektu i zrób commit scalenia. \
         Nie scalaj `{branch}` do `{base}`.",
        files.join(", ")
    )
}

/// "feat/theme" in submodule "web" → "web--feat-theme".
pub fn fix_folder_name(repo: &str, branch: &str) -> String {
    let clean = |s: &str| s.replace(['/', '\\', ':'], "-");
    if repo.is_empty() {
        clean(branch)
    } else {
        format!("{}--{}", clean(repo), clean(branch))
    }
}

/// The branch's linked worktree, the repository folder when the branch is checked out there,
/// else a new worktree at `fix_root/<name>`.
pub fn fix_dir(
    dir: &Path,
    worktrees: &[WorktreeInfo],
    branch: &str,
    fix_root: &Path,
    name: &str,
) -> Result<PathBuf, GitError> {
    if let Some(w) = worktrees
        .iter()
        .find(|w| w.branch.as_deref() == Some(branch))
    {
        return Ok(if w.is_main {
            dir.to_path_buf()
        } else {
            PathBuf::from(&w.path)
        });
    }
    let path = fix_root.join(name);
    if !path.is_dir() {
        let p = path.to_string_lossy().to_string();
        run_git(dir, &["worktree", "add", &p, branch])?;
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_is_one_line_with_the_files() {
        let p = fix_prompt("feat/theme", "main", &["app.txt".into(), "b.rs".into()]);
        assert!(!p.contains('\n'));
        assert!(p.contains("`main` do `feat/theme`") && p.contains("`app.txt`, `b.rs`"));
        assert_eq!(fix_folder_name("", "feat/theme"), "feat-theme");
        assert_eq!(fix_folder_name("web", "a/b"), "web--a-b");
    }
}
