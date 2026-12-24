//! Tokens and cost per project and model, from what the status line reported into history.
//! Claude Code's token fields hold only the last response (code.claude.com/docs/en/statusline),
//! so its conversations count with their cost and no tokens. agy's totals grow with the
//! conversation.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use super::cost::{add_usd, Spend};
use super::HistoryRecord;
use crate::config::{AgentProfile, Provider};

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TokenStats {
    pub project_id: String,
    /// The model the status line named; None when none was named.
    pub model: Option<String>,
    /// Only when `model` is None: the agent profile, whose model the UI shows instead.
    pub agent_id: Option<String>,
    /// None for Claude Code, which reports no conversation totals.
    pub input: Option<u64>,
    pub output: Option<u64>,
    /// Estimate at API list prices; None when no conversation reported one.
    pub cost_usd: Option<f64>,
    pub conversations: u32,
}

/// One conversation: its largest totals (they only grow while it lasts), its cost and last model.
#[derive(Default)]
struct Conversation {
    agent_id: Option<String>,
    model: Option<String>,
    input: u64,
    output: u64,
    spend: Option<Spend>,
}

/// Whether Claude Code reported these numbers. A removed agent is told by its model's name.
fn claude_code(agents: &[AgentProfile], agent_id: Option<&str>, model: Option<&str>) -> bool {
    let Some(id) = agent_id else { return false };
    match agents.iter().find(|a| a.id == id) {
        Some(a) => a.provider == Provider::Claude,
        None => model.is_some_and(|m| m.starts_with("claude")),
    }
}

/// Sums per (project, model). A conversation is its Claude id, otherwise its 2O session;
/// its tokens count with their maximum and its cost as in `cost.rs`, so repeated reports are not
/// added twice. Records with neither are skipped. Records are expected oldest first.
pub fn token_stats(records: &[HistoryRecord], agents: &[AgentProfile]) -> Vec<TokenStats> {
    let mut convs: HashMap<(&str, &str), Conversation> = HashMap::new();
    for r in records {
        if r.input_tokens.is_none() && r.output_tokens.is_none() && r.cost_usd.is_none() {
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
        if let Some(usd) = r.cost_usd {
            Spend::see(&mut c.spend, usd);
        }
        if r.model.is_some() {
            c.model = r.model.clone();
        }
    }
    let mut groups: BTreeMap<(String, Option<String>, Option<String>, bool), TokenStats> =
        BTreeMap::new();
    for ((project, _), c) in convs {
        let claude = claude_code(agents, c.agent_id.as_deref(), c.model.as_deref());
        let agent = if c.model.is_none() { c.agent_id } else { None };
        let key = (project.to_string(), c.model, agent, claude);
        let s = groups.entry(key.clone()).or_insert_with(|| TokenStats {
            project_id: key.0,
            model: key.1,
            agent_id: key.2,
            ..Default::default()
        });
        if !claude {
            s.input = Some(s.input.unwrap_or(0) + c.input);
            s.output = Some(s.output.unwrap_or(0) + c.output);
        }
        s.cost_usd = add_usd(s.cost_usd, c.spend.map(Spend::total));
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
