//! The prompt wizard is optional: a bad one is dropped and the rest of the pack works.

use std::collections::HashSet;

use serde_json::Value;

use super::pack_types::Wizard;

/// The same list as `WIZARD_LABELS` in scripts/learning-pack-wizard.mjs.
const LABELS: &str = "title kindStep questionStep resultStep next back cancel unknown \
    answerPlaceholder before after whyFix missing added rules use tooLong needsHelp fix \
    sendAnyway dontAskAgain askAbout askAboutWhy";

/// The wizard, or `None` with the warning to show.
pub fn check(value: Value) -> (Option<Wizard>, Option<String>) {
    let empty_text = has_empty_text(&value);
    let problem = match serde_json::from_value::<Option<Wizard>>(value) {
        Ok(None) => return (None, None),
        Ok(Some(_)) if empty_text => "a text is empty".into(),
        Ok(Some(w)) => match problem(&w) {
            None => return (Some(w), None),
            Some(p) => p,
        },
        Err(e) => e.to_string(),
    };
    let warning = format!("The prompt wizard in the learning pack is turned off: {problem}");
    (None, Some(warning))
}

fn has_empty_text(value: &Value) -> bool {
    match value {
        Value::String(s) => s.trim().is_empty(),
        Value::Array(items) => items.iter().any(has_empty_text),
        Value::Object(fields) => fields.values().any(has_empty_text),
        _ => false,
    }
}

fn problem(w: &Wizard) -> Option<String> {
    let mut labels = LABELS.split_whitespace();
    if let Some(key) = labels.find(|key| !w.labels.contains_key(*key)) {
        return Some(format!("the label \"{key}\" is missing"));
    }
    if w.kinds.is_empty() || w.kinds.iter().any(|k| k.questions.is_empty()) {
        return Some("a list of kinds or questions is empty".into());
    }
    let mut ids = HashSet::new();
    let kinds = w.kinds.iter().map(|k| &k.id);
    let questions = w.kinds.iter().flat_map(|k| &k.questions).map(|q| &q.id);
    let rules = w.rules.iter().map(|r| &r.id);
    let twice = kinds
        .chain(questions)
        .chain(rules)
        .find(|id| !ids.insert(*id));
    twice.map(|id| format!("the id \"{id}\" is used twice"))
}
