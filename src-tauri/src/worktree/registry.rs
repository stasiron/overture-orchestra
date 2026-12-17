//! `<app_local_data_dir>/worktrees.json`: the worktrees 2O created.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeRecord {
    pub project_id: String,
    /// Plan id ("<slug>" or "<repo>/<slug>"); older 2O versions saved it as `planSlug`.
    #[serde(alias = "planSlug")]
    pub plan_id: String,
    /// Repository of the plan ("" = the project folder).
    #[serde(default)]
    pub repo: String,
    pub step: u32,
    pub branch: String,
    pub base: String,
    pub path: String,
    pub created_at_ms: u64,
}

pub struct WorktreeRegistry {
    path: PathBuf,
    items: Mutex<Vec<WorktreeRecord>>,
}

impl WorktreeRegistry {
    /// A missing or unreadable file starts empty; git itself still knows the worktrees.
    pub fn load(path: PathBuf) -> Self {
        let items = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self {
            path,
            items: Mutex::new(items),
        }
    }

    fn items(&self) -> std::sync::MutexGuard<'_, Vec<WorktreeRecord>> {
        self.items.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn find(&self, project_id: &str, plan_id: &str, step: u32) -> Option<WorktreeRecord> {
        self.items()
            .iter()
            .find(|r| r.project_id == project_id && r.plan_id == plan_id && r.step == step)
            .cloned()
    }

    pub fn for_project(&self, project_id: &str) -> Vec<WorktreeRecord> {
        let items = self.items();
        items
            .iter()
            .filter(|r| r.project_id == project_id)
            .cloned()
            .collect()
    }

    /// Adds or replaces the record of that step and saves the file.
    pub fn put(&self, r: WorktreeRecord) -> Result<(), String> {
        let mut items = self.items();
        items.retain(|x| {
            !(x.project_id == r.project_id && x.plan_id == r.plan_id && x.step == r.step)
        });
        items.push(r);
        self.save(&items)
    }

    /// Forgets the worktree of a branch (after cleanup) and saves the file.
    pub fn remove(&self, project_id: &str, branch: &str) -> Result<(), String> {
        let mut items = self.items();
        items.retain(|x| !(x.project_id == project_id && x.branch == branch));
        self.save(&items)
    }

    fn save(&self, items: &[WorktreeRecord]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(step: u32, path: &str) -> WorktreeRecord {
        WorktreeRecord {
            project_id: "p1".into(),
            plan_id: "login".into(),
            repo: String::new(),
            step,
            branch: format!("2o/login/step-{step}"),
            base: "main".into(),
            path: path.into(),
            created_at_ms: 1,
        }
    }

    #[test]
    fn put_find_and_reload() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("worktrees.json");
        let r = WorktreeRegistry::load(file.clone());
        r.put(rec(1, "a")).unwrap();
        r.put(rec(2, "b")).unwrap();
        r.put(rec(1, "c")).unwrap();
        let again = WorktreeRegistry::load(file);
        assert_eq!(again.find("p1", "login", 1).unwrap().path, "c");
        assert_eq!(again.for_project("p1").len(), 2);
        assert!(again.find("p2", "login", 1).is_none());
    }

    #[test]
    fn reads_records_of_older_versions() {
        let old = r#"[{"projectId":"p1","planSlug":"login","step":1,"branch":"b","base":"main","path":"x","createdAtMs":1}]"#;
        let r: Vec<WorktreeRecord> = serde_json::from_str(old).unwrap();
        assert_eq!((r[0].plan_id.as_str(), r[0].repo.as_str()), ("login", ""));
    }
}
