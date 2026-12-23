//! What a downloaded model can do, from `ollama show -v <model>` (layout checked on 2026-12-24 with ollama 0.40.25):
//! sections are indented by two spaces, their rows by four, and two or more spaces separate a name from its value.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use crate::hardware::run::quiet;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ModelInfo {
    /// Billions of parameters.
    pub params_b: Option<f64>,
    /// The longest context the model supports, in tokens.
    pub context_max: Option<u64>,
    pub tools: bool,
    /// Memory for one token of context; `None` when the metadata does not say.
    pub kv_bytes_per_token: Option<u64>,
}

/// `14.8B`, `567.75M` in billions.
fn billions(text: &str) -> Option<f64> {
    let unit = text.chars().last()?;
    let number: f64 = text.strip_suffix(unit)?.parse().ok()?;
    match unit {
        'K' => Some(number / 1e6),
        'M' => Some(number / 1e3),
        'B' => Some(number),
        'T' => Some(number * 1e3),
        _ => None,
    }
}

/// `None` when the text is not a model description.
pub fn parse_show(out: &str) -> Option<ModelInfo> {
    let mut section = "";
    let mut tools = false;
    let mut rows: HashMap<(&str, &str), &str> = HashMap::new();
    for line in out.lines() {
        let text = line.trim();
        match line.len() - line.trim_start().len() {
            2 => section = text,
            4 if section == "Capabilities" => tools |= text == "tools",
            _ => {
                if let Some((name, value)) = text.split_once("  ") {
                    rows.insert((section, name), value.trim());
                }
            }
        }
    }
    let arch = *rows.get(&("Model", "architecture"))?;
    // Large numbers are printed as 1e+06; a list such as [8 8 8 ...+45 more] is not a number.
    let number = |section: &str, name: &str| -> Option<u64> {
        let value: f64 = rows.get(&(section, name))?.parse().ok()?;
        (value >= 1.0).then_some(value as u64)
    };
    let meta = |name: &str| number("Metadata", &format!("{arch}.{name}"));
    let key_length = meta("attention.key_length").or_else(|| {
        let heads = meta("attention.head_count")?;
        Some(meta("embedding_length")? / heads)
    });
    // Keys and values, two bytes each, for every layer.
    let kv = |key_length: u64| {
        Some(2 * meta("block_count")? * meta("attention.head_count_kv")? * key_length * 2)
    };
    Some(ModelInfo {
        params_b: rows.get(&("Model", "parameters")).and_then(|p| billions(p)),
        context_max: number("Model", "context length"),
        tools,
        kv_bytes_per_token: key_length.and_then(kv),
    })
}

type Cache = Mutex<BTreeMap<(String, String), ModelInfo>>;

/// Answers already read, by name and ID, so Ollama is asked once per model.
static CACHE: Cache = Mutex::new(BTreeMap::new());

fn cached(
    cache: &Cache,
    name: &str,
    id: &str,
    read: impl FnOnce() -> Option<ModelInfo>,
) -> Option<ModelInfo> {
    let key = (name.to_string(), id.to_string());
    if let Some(info) = cache.lock().ok()?.get(&key) {
        return Some(info.clone());
    }
    let info = read()?;
    cache.lock().ok()?.insert(key, info.clone());
    Some(info)
}

/// `None` when Ollama does not answer; asked again next time.
pub fn model_info(command: &str, name: &str, id: &str) -> Option<ModelInfo> {
    cached(&CACHE, name, id, || {
        parse_show(&quiet(command, &["show", "-v", name])?)
    })
}

#[cfg(test)]
#[path = "model_info_tests.rs"]
mod tests;
