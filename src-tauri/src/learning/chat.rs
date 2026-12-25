//! The chat with the robot in `learning/chat.json`: the person's questions and the robot's answers,
//! never terminal text.

use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::progress::{load_json, save_json, ProgressError};

pub const CHAT_LIMIT: usize = 200;
const MAX_TEXT: usize = 2000;

/// Serializes read-modify-write cycles of the file.
static LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Speaker {
    User,
    Bot,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatEntry {
    pub at_ms: u64,
    pub role: Speaker,
    pub text: String,
    /// The place an answer points at.
    #[serde(default)]
    pub place: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Chat {
    pub version: u32,
    /// Oldest first.
    pub messages: Vec<ChatEntry>,
}

impl Default for Chat {
    fn default() -> Self {
        Chat {
            version: 1,
            messages: Vec::new(),
        }
    }
}

fn load(path: &Path) -> Result<Chat, ProgressError> {
    load_json(path, |c: &Chat| c.version == 1)
}

pub fn read_chat(path: &Path) -> Result<Chat, ProgressError> {
    let _guard = LOCK.lock().map_err(|_| ProgressError::Lock)?;
    load(path)
}

/// Adds one message and keeps the newest `CHAT_LIMIT`.
pub fn add_message(path: &Path, mut entry: ChatEntry) -> Result<Chat, ProgressError> {
    let _guard = LOCK.lock().map_err(|_| ProgressError::Lock)?;
    let mut chat = load(path)?;
    if let Some((end, _)) = entry.text.char_indices().nth(MAX_TEXT) {
        entry.text.truncate(end);
    }
    chat.messages.push(entry);
    let extra = chat.messages.len().saturating_sub(CHAT_LIMIT);
    chat.messages.drain(..extra);
    save_json(path, &chat)?;
    Ok(chat)
}

pub fn clear_chat(path: &Path) -> Result<Chat, ProgressError> {
    let _guard = LOCK.lock().map_err(|_| ProgressError::Lock)?;
    let empty = Chat::default();
    save_json(path, &empty)?;
    Ok(empty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(n: u64, text: &str) -> ChatEntry {
        ChatEntry {
            at_ms: n,
            role: Speaker::User,
            text: text.into(),
            place: None,
        }
    }

    #[test]
    fn keeps_the_newest_messages_and_can_be_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("learning").join("chat.json");
        assert_eq!(read_chat(&path).unwrap(), Chat::default());
        for n in 0..=CHAT_LIMIT as u64 {
            add_message(&path, entry(n, "hej")).unwrap();
        }
        let chat = read_chat(&path).unwrap();
        assert_eq!(chat.messages.len(), CHAT_LIMIT);
        assert_eq!(chat.messages[0].at_ms, 1);
        let chat = add_message(&path, entry(0, &"ż".repeat(MAX_TEXT + 5))).unwrap();
        assert_eq!(chat.messages.last().unwrap().text, "ż".repeat(MAX_TEXT));
        assert!(clear_chat(&path).unwrap().messages.is_empty());
        assert!(read_chat(&path).unwrap().messages.is_empty());
    }

    #[test]
    fn a_damaged_file_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("chat.json");
        std::fs::write(&path, "{\"version\":2,\"messages\":[]}").unwrap();
        assert_eq!(read_chat(&path).unwrap(), Chat::default());
        assert!(dir.path().join("chat.bad.json").exists() && !path.exists());
    }
}
