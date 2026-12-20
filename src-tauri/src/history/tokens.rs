//! Tokens per project and model, from the totals the status line reported into history.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use super::HistoryRecord;

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TokenStats {
    pub project_id: String,
    /// The model the status line named; None when none was named.
    pub model: Option<String>,
    /// Only when `model` is None: the agent profile, whose model the UI shows instead.
    pub agent_id: Option<String>,
    pub input: u64,
    pub output: u64,
    pub conversations: u32,
}

/// One conversation: its largest totals (they only grow while it lasts) and its last named model.
#[derive(Default)]
struct Conversation {
    agent_id: Option<String>,
    model: Option<String>,
    input: u64,
    output: u64,
}

/// Sums per (project, model). A conversation is its Claude id, otherwise its 2O session;
/// it counts with its maximum, so repeated reports are not added twice. Records without
/// tokens are skipped. Records are expected oldest first.
pub fn token_stats(records: &[HistoryRecord]) -> Vec<TokenStats> {
    let mut convs: HashMap<(&str, &str), Conversation> = HashMap::new();
    for r in records {
        if r.input_tokens.is_none() && r.output_tokens.is_none() {
            continue;
        }
        let key = r.conversation_id.as_deref().unwrap_or(&r.session_id);
        let c = convs
            .entry((&r.project_id, key))
            .or_insert_with(|| Conversation {
                agent_id: r.agent_id.clone(),
                ..Default::default()
            });
        c.input = c.input.max(r.input_tokens.unwrap_or(0));
        c.output = c.output.max(r.output_tokens.unwrap_or(0));
        if r.model.is_some() {
            c.model = r.model.clone();
        }
    }
    let mut groups: BTreeMap<(String, Option<String>, Option<String>), TokenStats> =
        BTreeMap::new();
    for ((project, _), c) in convs {
        let agent = if c.model.is_none() { c.agent_id } else { None };
        let key = (project.to_string(), c.model, agent);
        let s = groups.entry(key.clone()).or_insert_with(|| TokenStats {
            project_id: key.0,
            model: key.1,
            agent_id: key.2,
            ..Default::default()
        });
        s.input += c.input;
        s.output += c.output;
        s.conversations += 1;
    }
    groups.into_values().collect()
}

/// The start of the last `days` days before `now_ms`.
pub fn from_ms(days: u32, now_ms: u64) -> u64 {
    now_ms.saturating_sub(u64::from(days) * 24 * 3600 * 1000)
}

#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tests;
