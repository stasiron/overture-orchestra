use serde::{Deserialize, Serialize};

use crate::config::Provider;

/// Which conversation an agent session starts with.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum ConversationMode {
    New,
    /// The agent's most recent conversation.
    Continue,
    /// The agent's own conversation picker.
    Pick,
    Resume {
        id: String,
    },
}

/// Agent flags for the conversation. `new_id` names a new Claude conversation,
/// so 2O can resume exactly that one later without reading the agent's files.
pub fn conversation_args(
    provider: &Provider,
    mode: &ConversationMode,
    new_id: Option<&str>,
) -> Vec<String> {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect();
    match (provider, mode) {
        (Provider::Claude, ConversationMode::New) => match new_id {
            Some(id) => v(&["--session-id", id]),
            None => vec![],
        },
        (Provider::Claude, ConversationMode::Continue) => v(&["--continue"]),
        (Provider::Claude, ConversationMode::Pick) => v(&["--resume"]),
        (Provider::Claude, ConversationMode::Resume { id }) => v(&["--resume", id]),
        (Provider::Antigravity, ConversationMode::New) => vec![],
        (Provider::Antigravity, ConversationMode::Continue | ConversationMode::Pick) => {
            v(&["--continue"])
        }
        (Provider::Antigravity, ConversationMode::Resume { id }) => v(&["--conversation", id]),
        (Provider::Codex | Provider::Custom, _) => vec![],
    }
}

/// Whether 2O can give this provider's new conversations an id up front.
pub fn assigns_ids(provider: &Provider) -> bool {
    *provider == Provider::Claude
}

#[cfg(test)]
mod tests {
    use super::*;
    use ConversationMode::*;

    fn resume() -> ConversationMode {
        Resume { id: "abc".into() }
    }

    #[test]
    fn claude_flags() {
        let c = Provider::Claude;
        assert_eq!(
            conversation_args(&c, &New, Some("u1")),
            ["--session-id", "u1"]
        );
        assert!(conversation_args(&c, &New, None).is_empty());
        assert_eq!(conversation_args(&c, &Continue, None), ["--continue"]);
        assert_eq!(conversation_args(&c, &Pick, None), ["--resume"]);
        assert_eq!(conversation_args(&c, &resume(), None), ["--resume", "abc"]);
    }

    #[test]
    fn antigravity_flags() {
        let a = Provider::Antigravity;
        assert!(conversation_args(&a, &New, Some("u1")).is_empty());
        assert_eq!(conversation_args(&a, &Continue, None), ["--continue"]);
        assert_eq!(conversation_args(&a, &Pick, None), ["--continue"]);
        assert_eq!(
            conversation_args(&a, &resume(), None),
            ["--conversation", "abc"]
        );
    }

    #[test]
    fn other_providers_get_nothing() {
        assert!(conversation_args(&Provider::Codex, &Continue, None).is_empty());
        assert!(!assigns_ids(&Provider::Custom));
        assert!(assigns_ids(&Provider::Claude));
    }

    #[test]
    fn mode_json_shape() {
        let j = serde_json::to_string(&resume()).unwrap();
        assert_eq!(j, r#"{"mode":"resume","id":"abc"}"#);
        let m: ConversationMode = serde_json::from_str(r#"{"mode":"pick"}"#).unwrap();
        assert_eq!(m, Pick);
    }
}
