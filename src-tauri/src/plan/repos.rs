//! The git repositories of a project that may hold plans: its folder and its submodules.

use std::path::{Path, PathBuf};

use super::list::TASKS_DIR;
use super::load::PLAN_SUFFIX;

/// "" (the project folder) first, then every `path = …` of `.gitmodules` (forward slashes).
pub fn plan_repos(project: &Path) -> Vec<String> {
    let mut repos = vec![String::new()];
    let text = std::fs::read_to_string(project.join(".gitmodules")).unwrap_or_default();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("path") else {
            continue;
        };
        let Some(value) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let p = value
            .trim()
            .replace('\\', "/")
            .trim_matches('/')
            .to_string();
        if !p.is_empty() && !p.split('/').any(|part| part == "..") && !repos.contains(&p) {
            repos.push(p);
        }
    }
    repos
}

/// The folder of a repository ("" = the project itself).
pub fn repo_dir(project: &Path, repo: &str) -> PathBuf {
    if repo.is_empty() {
        project.to_path_buf()
    } else {
        project.join(repo)
    }
}

/// `.tasks/<slug>.plan.json`, relative to the plan's own repository (and to its worktrees).
pub fn plan_file_in_repo(slug: &str) -> PathBuf {
    Path::new(TASKS_DIR).join(format!("{slug}{PLAN_SUFFIX}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_and_submodules() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(plan_repos(dir.path()), [""]);
        std::fs::write(
            dir.path().join(".gitmodules"),
            "[submodule \"pg\"]\n\tpath = party-games\n\turl = x\n[submodule \"b\"]\n  path=libs\\b/\n\
             [submodule \"bad\"]\n\tpath = ../outside\n[submodule \"dup\"]\n\tpath = party-games\n",
        )
        .unwrap();
        assert_eq!(plan_repos(dir.path()), ["", "party-games", "libs/b"]);
        assert_eq!(repo_dir(Path::new("C:/p"), ""), Path::new("C:/p"));
        assert_eq!(
            repo_dir(Path::new("C:/p"), "party-games"),
            Path::new("C:/p/party-games")
        );
        assert_eq!(
            plan_file_in_repo("login"),
            Path::new(".tasks/login.plan.json")
        );
    }
}
