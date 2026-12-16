//! Conversations started from 2O (id, project, agent, title), so they can be resumed.
//! Only what 2O itself chose is stored; the agents' own files are never read.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::command::sanitize_prompt;
use crate::pty::SessionInfo;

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

/// The entry for a 2O session whose agent conversation has its first message.
pub fn record_for(info: &SessionInfo) -> Option<RecentConversation> {
    let (Some(id), Some(agent), true) = (&info.conversation_id, &info.agent_id, info.has_history)
    else {
        return None;
    };
    Some(RecentConversation {
        id: id.clone(),
        project_id: info.project_id.clone(),
        agent_id: agent.clone(),
        title: info.title.clone(),
        started_at_ms: info.started_at_ms,
    })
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

    /// Adds the conversation unless it is already listed (keeps its prompt title).
    pub fn ensure(&self, c: RecentConversation) -> Result<(), String> {
        let known = {
            let items = self.items.lock().unwrap_or_else(|e| e.into_inner());
            items.iter().any(|x| x.id == c.id)
        };
        if known {
            return Ok(());
        }
        self.add(c)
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
#[path = "conversations_tests.rs"]
mod tests;
