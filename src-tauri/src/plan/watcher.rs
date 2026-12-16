//! Live refresh: watches `.tasks/` of projects and their step worktrees and reports
//! which project's plans changed (debounced 300 ms).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use super::list::TASKS_DIR;
use super::load::plan_slug;
use super::repos::{plan_repos, repo_dir};

pub const DEBOUNCE: Duration = Duration::from_millis(300);

pub trait PlanSink: Send + Sync {
    fn plans_changed(&self, project_id: &str);
}

type Watched = Arc<Mutex<HashMap<PathBuf, String>>>;

/// The `.tasks` folder itself (created or removed) or a `TODO-*.md` inside it.
pub fn is_plan_path(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string());
    let parent_is_tasks = path
        .parent()
        .and_then(|p| p.file_name())
        .is_some_and(|n| n == TASKS_DIR);
    match name {
        Some(n) if n == TASKS_DIR => true,
        Some(n) => parent_is_tasks && plan_slug(&n).is_some(),
        None => false,
    }
}

fn lock(w: &Watched) -> std::sync::MutexGuard<'_, HashMap<PathBuf, String>> {
    w.lock().unwrap_or_else(|e| e.into_inner())
}

fn debounce(rx: Receiver<String>, sink: Arc<dyn PlanSink>) {
    while let Ok(first) = rx.recv() {
        let mut ids = HashSet::from([first]);
        loop {
            match rx.recv_timeout(DEBOUNCE) {
                Ok(id) => {
                    ids.insert(id);
                }
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        for id in ids {
            sink.plans_changed(&id);
        }
    }
}

pub struct PlanWatcher {
    watcher: Mutex<Option<RecommendedWatcher>>,
    watched: Watched,
}

impl PlanWatcher {
    /// Without a working file watcher plans still load; they just do not refresh by themselves.
    pub fn new(sink: Arc<dyn PlanSink>) -> Self {
        let watched: Watched = Arc::default();
        let (tx, rx) = channel::<String>();
        std::thread::spawn(move || debounce(rx, sink));
        let map = watched.clone();
        let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(event) = res else { return };
            let map = lock(&map);
            for path in event.paths.iter().filter(|p| is_plan_path(p)) {
                if let Some(id) = path.parent().and_then(|dir| map.get(dir)) {
                    let _ = tx.send(id.clone());
                }
            }
        })
        .ok();
        Self {
            watcher: Mutex::new(watcher),
            watched,
        }
    }

    /// Watches exactly these folders (those that exist) for the project.
    pub fn sync(&self, project_id: &str, dirs: &[PathBuf]) {
        let mut guard = self.watcher.lock().unwrap_or_else(|e| e.into_inner());
        let Some(w) = guard.as_mut() else { return };
        let mut map = lock(&self.watched);
        let wanted: HashSet<&PathBuf> = dirs.iter().filter(|d| d.is_dir()).collect();
        let stale: Vec<PathBuf> = map
            .iter()
            .filter(|(d, id)| *id == project_id && !wanted.contains(d))
            .map(|(d, _)| d.clone())
            .collect();
        for d in stale {
            let _ = w.unwatch(&d);
            map.remove(&d);
        }
        for d in wanted {
            if !map.contains_key(d) && w.watch(d, RecursiveMode::NonRecursive).is_ok() {
                map.insert(d.clone(), project_id.to_string());
            }
        }
    }

    pub fn watched_count(&self) -> usize {
        lock(&self.watched).len()
    }
}

/// The folders to watch: the project and each submodule folder (to see `.tasks` appear),
/// their `.tasks`, and the `.tasks` of every step worktree.
pub fn plan_dirs(project: &Path, worktrees: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for repo in plan_repos(project) {
        let dir = repo_dir(project, &repo);
        dirs.push(dir.join(TASKS_DIR));
        dirs.push(dir);
    }
    dirs.extend(worktrees.iter().map(|w| w.join(TASKS_DIR)));
    dirs
}

#[cfg(test)]
#[path = "watcher_tests.rs"]
mod tests;
