//! Context and plan limits of Claude Code sessions, taken only from what Claude Code
//! itself hands to its status line command (stdin JSON). No tokens, no network,
//! no reading of Claude's own files.

pub mod agy;
pub mod agy_trust;
pub mod cli;
pub mod ponytail;
pub mod store;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub used_pct: f64,
    pub resets_at_ms: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UsageReport {
    /// 2O session id.
    pub session_id: String,
    /// Claude's own conversation id.
    pub conversation_id: Option<String>,
    pub context_used_pct: Option<f64>,
    pub context_size: Option<u64>,
    pub five_hour: Option<Limit>,
    pub seven_day: Option<Limit>,
    /// Tokens sent / received. agy: totals of the conversation so far. Claude Code: only the
    /// last response and what is in the context window, so they are not a conversation's use.
    #[serde(default)]
    pub input_tokens: Option<u64>,
    #[serde(default)]
    pub output_tokens: Option<u64>,
    /// The model id the status line names (`model.id`, else `model.display_name`).
    #[serde(default)]
    pub model: Option<String>,
    /// Claude Code's own estimate at API list prices, not a bill; None for programs without it.
    #[serde(default)]
    pub cost_usd: Option<f64>,
    /// `cost_usd` when the human sent the last prompt.
    #[serde(default)]
    pub turn_start_usd: Option<f64>,
    /// Time spent waiting for the model.
    #[serde(default)]
    pub api_ms: Option<u64>,
    /// The ponytail level the human chose in this session; None until then.
    #[serde(default)]
    pub ponytail: Option<String>,
    pub at_ms: u64,
}

/// Where Claude sessions started in 2O get their status line settings and report to.
pub struct UsagePaths {
    /// None when the settings file could not be written: sessions start without it.
    pub settings: Option<PathBuf>,
    /// The same for `agy` sessions (status line only).
    pub agy_settings: Option<PathBuf>,
    pub dir: PathBuf,
}

impl UsagePaths {
    /// `<app_local_data_dir>`, the parent of the `status` folder (see `cli::prepare`).
    pub fn data_dir(&self) -> Option<&std::path::Path> {
        self.dir.parent()
    }
}

/// Seconds or milliseconds since the epoch, as a number; anything else is unknown.
fn time_ms(v: &Value) -> Option<u64> {
    let n = v.as_f64()?;
    let ms = if n < 1e12 { n * 1000.0 } else { n };
    (ms > 0.0).then_some(ms as u64)
}

fn limit(v: &Value) -> Option<Limit> {
    Some(Limit {
        used_pct: v.get("used_percentage")?.as_f64()?,
        resets_at_ms: v.get("resets_at").and_then(time_ms),
    })
}

fn model(v: &Value) -> Option<String> {
    let name = v["id"].as_str().filter(|m| !m.is_empty());
    let name = name.or_else(|| v["display_name"].as_str().filter(|m| !m.is_empty()));
    name.map(String::from)
}

pub fn parse(json: &str, session_id: &str, now_ms: u64) -> Option<UsageReport> {
    let v: Value = serde_json::from_str(json).ok()?;
    let ctx = &v["context_window"];
    let limits = &v["rate_limits"];
    Some(UsageReport {
        session_id: session_id.to_string(),
        conversation_id: v["session_id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .map(String::from),
        context_used_pct: ctx["used_percentage"].as_f64(),
        context_size: ctx["context_window_size"].as_u64(),
        five_hour: limit(&limits["five_hour"]),
        seven_day: limit(&limits["seven_day"]),
        input_tokens: ctx["total_input_tokens"].as_u64(),
        output_tokens: ctx["total_output_tokens"].as_u64(),
        model: model(&v["model"]),
        cost_usd: v["cost"]["total_cost_usd"].as_f64(),
        turn_start_usd: None,
        ponytail: None,
        api_ms: v["cost"]["total_api_duration_ms"].as_u64(),
        at_ms: now_ms,
    })
}

fn left(used: f64) -> f64 {
    (100.0 - used).clamp(0.0, 100.0).round()
}

/// The text Claude Code shows in its status line for sessions started by 2O.
pub fn line(r: Option<&UsageReport>) -> String {
    let mut parts = vec!["2O".to_string()];
    if let Some(r) = r {
        if let Some(c) = r.context_used_pct {
            parts.push(format!("context {}% left", left(c)));
        }
        if let Some(l) = &r.five_hour {
            parts.push(format!("5h limit {}% left", left(l.used_pct)));
        }
        if let Some(l) = &r.seven_day {
            parts.push(format!("week {}% left", left(l.used_pct)));
        }
    }
    parts.join(" · ")
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
