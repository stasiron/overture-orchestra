use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

use crate::config::defaults::next_project_color;
use crate::config::store;
use crate::config::validate::validate;
use crate::config::{AppConfig, Project};

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub config_path: PathBuf,
    pub warnings: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectCheck {
    pub exists: bool,
    pub is_git_repo: bool,
}

pub fn check_project(path: &str) -> ProjectCheck {
    let p = Path::new(path);
    ProjectCheck {
        exists: p.is_dir(),
        is_git_repo: p.join(".git").exists(),
    }
}

fn same_path(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_lowercase();
    norm(a) == norm(b)
}

impl AppState {
    pub fn load(config_path: PathBuf) -> Self {
        let (cfg, warnings) = store::load(&config_path);
        Self {
            config: Mutex::new(cfg),
            config_path,
            warnings,
        }
    }

    pub fn snapshot(&self) -> Result<AppConfig, String> {
        self.config
            .lock()
            .map(|c| c.clone())
            .map_err(|_| "Config state is unavailable".to_string())
    }

    /// Applies `f` to a copy, validates, saves to disk, then publishes the copy.
    fn modify<T>(&self, f: impl FnOnce(&mut AppConfig) -> Result<T, String>) -> Result<T, String> {
        let mut guard = self
            .config
            .lock()
            .map_err(|_| "Config state is unavailable".to_string())?;
        let mut next = guard.clone();
        let out = f(&mut next)?;
        let errors = validate(&next);
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        store::save(&self.config_path, &next).map_err(|e| e.to_string())?;
        *guard = next;
        Ok(out)
    }

    pub fn save_config(&self, cfg: AppConfig) -> Result<(), String> {
        self.modify(|c| {
            *c = cfg;
            Ok(())
        })
    }

    pub fn add_project(&self, path: &str) -> Result<Project, String> {
        if !check_project(path).exists {
            return Err(format!("Folder does not exist: {path}"));
        }
        self.modify(|c| {
            if c.projects.iter().any(|p| same_path(&p.path, path)) {
                return Err(format!("Project is already added: {path}"));
            }
            let name = Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string());
            let used: Vec<String> = c.projects.iter().map(|p| p.color.clone()).collect();
            let project = Project {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                path: path.to_string(),
                color: next_project_color(&used),
                github_enabled: false,
            };
            c.projects.push(project.clone());
            Ok(project)
        })
    }

    pub fn update_project(&self, project: Project) -> Result<(), String> {
        self.modify(|c| {
            let slot = c
                .projects
                .iter_mut()
                .find(|p| p.id == project.id)
                .ok_or_else(|| format!("Project not found: {}", project.id))?;
            *slot = project;
            Ok(())
        })
    }

    pub fn set_terminals_detached(&self, detached: bool) -> Result<(), String> {
        self.modify(|c| {
            c.ui.terminals_detached = detached;
            Ok(())
        })
    }

    /// Removes the project from the list only; nothing is deleted on disk.
    pub fn remove_project(&self, id: &str) -> Result<(), String> {
        self.modify(|c| {
            let before = c.projects.len();
            c.projects.retain(|p| p.id != id);
            if c.projects.len() == before {
                return Err(format!("Project not found: {id}"));
            }
            Ok(())
        })
    }
}
