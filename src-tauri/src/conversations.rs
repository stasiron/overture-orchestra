//! Conversations started from 2O (id, project, agent, title), so they can be resumed.
//! Only what 2O itself chose is stored; the agents' own files are never read.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::command::sanitize_prompt;

pub const MAX_RECENT: usize = 100;
const TITLE_CHARS: usize = 60;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecentConversation {
    pub id: String,
    pub project_id: String,
    pub agent_id: String,
    pub title: String,
    pub started_at_ms: u64,
}

/// First words of the prompt, or the agent's name when there was no prompt.
pub fn title_for(prompt: Option<&str>, agent_label: &str) -> String {
    let p = prompt.map(sanitize_prompt).unwrap_or_default();
    if p.is_empty() {
        return agent_label.to_string();
    }
    if p.chars().count() <= TITLE_CHARS {
        return p;
    }
    let cut: String = p.chars().take(TITLE_CHARS).collect();
    format!("{}…", cut.trim_end())
}

pub struct ConversationStore {
    path: PathBuf,
    items: Mutex<Vec<RecentConversation>>,
}

fn read(path: &Path) -> Vec<RecentConversation> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

impl ConversationStore {
    /// A missing or unreadable file starts an empty list (it is only a convenience).
    pub fn load(path: PathBuf) -> Self {
        let items = Mutex::new(read(&path));
        Self { path, items }
    }

    /// Newest first; the same id moves to the top; at most 100 are kept.
    pub fn add(&self, c: RecentConversation) -> Result<(), String> {
        let mut items = self.items.lock().unwrap_or_else(|e| e.into_inner());
        items.retain(|x| x.id != c.id);
        items.insert(0, c);
        items.truncate(MAX_RECENT);
        let json = serde_json::to_string_pretty(&*items).map_err(|e| e.to_string())?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    pub fn recent(&self, project_id: &str) -> Vec<RecentConversation> {
        let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
        items
            .iter()
            .filter(|c| c.project_id == project_id)
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conv(id: &str, project: &str, t: u64) -> RecentConversation {
        RecentConversation {
            id: id.into(),
            project_id: project.into(),
            agent_id: "claude-sonnet".into(),
            title: format!("task {id}"),
            started_at_ms: t,
        }
    }

    #[test]
    fn titles_come_from_the_prompt() {
        assert_eq!(title_for(Some("fix\nthe login"), "Claude"), "fix the login");
        assert_eq!(title_for(None, "Claude Sonnet"), "Claude Sonnet");
        assert_eq!(title_for(Some("  "), "Gemini"), "Gemini");
        let long = title_for(Some(&"ż".repeat(80)), "x");
        assert_eq!(long.chars().count(), 61);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn add_persists_newest_first_per_project() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("conversations.json");
        let s = ConversationStore::load(path.clone());
        s.add(conv("a", "p1", 1)).unwrap();
        s.add(conv("b", "p2", 2)).unwrap();
        s.add(conv("c", "p1", 3)).unwrap();
        s.add(conv("a", "p1", 4)).unwrap();
        let again = ConversationStore::load(path);
        let ids: Vec<_> = again.recent("p1").into_iter().map(|c| c.id).collect();
        assert_eq!(ids, ["a", "c"]);
        assert_eq!(again.recent("p2").len(), 1);
    }

    #[test]
    fn keeps_at_most_100_and_survives_a_corrupt_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("conversations.json");
        std::fs::write(&path, "{ not json").unwrap();
        let s = ConversationStore::load(path);
        assert!(s.recent("p1").is_empty());
        for i in 0..120 {
            s.add(conv(&i.to_string(), "p1", i)).unwrap();
        }
        assert_eq!(s.recent("p1").len(), MAX_RECENT);
        assert_eq!(s.recent("p1")[0].id, "119");
    }
}
