//! Optional wave stop markers in a plan: visual dividers on the board only.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::model::Plan;

pub const MARKER_COLORS: [&str; 5] = ["red", "yellow", "green", "blue", "purple"];

fn default_color() -> String {
    "yellow".into()
}

/// A marker entry as written in `.tasks/<slug>.plan.json`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MarkerFile {
    pub after_wave: u32,
    pub text: String,
    #[serde(default = "default_color")]
    pub color: String,
}

/// A marker as the board shows it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanMarker {
    pub after_wave: u32,
    pub text: String,
    pub color: String,
}

impl From<MarkerFile> for PlanMarker {
    fn from(m: MarkerFile) -> Self {
        PlanMarker {
            after_wave: m.after_wave,
            text: m.text,
            color: m.color,
        }
    }
}

/// Number of waves computed from `dependsOn`, matching `layers` in `src/lib/logic/tree.ts`.
/// Call only when the plan has no dependency cycle.
pub fn wave_count(plan: &Plan) -> usize {
    if plan.steps.is_empty() {
        return 0;
    }
    let deps_by_id: HashMap<u32, Vec<u32>> = plan
        .steps
        .iter()
        .map(|s| (s.id, s.depends_on.clone()))
        .collect();
    let mut memo: HashMap<u32, usize> = HashMap::new();
    let mut visiting = HashSet::new();
    let mut distinct = HashSet::new();
    for s in &plan.steps {
        distinct.insert(depth(s.id, &deps_by_id, &mut memo, &mut visiting));
    }
    distinct.len()
}

fn depth(
    id: u32,
    deps_by_id: &HashMap<u32, Vec<u32>>,
    memo: &mut HashMap<u32, usize>,
    visiting: &mut HashSet<u32>,
) -> usize {
    if let Some(&d) = memo.get(&id) {
        return d;
    }
    if !visiting.insert(id) {
        return 0;
    }
    let d = deps_by_id
        .get(&id)
        .into_iter()
        .flatten()
        .filter(|dep| **dep != id && deps_by_id.contains_key(dep))
        .map(|dep| depth(*dep, deps_by_id, memo, visiting) + 1)
        .max()
        .unwrap_or(0);
    visiting.remove(&id);
    memo.insert(id, d);
    d
}

/// Validates marker fields. `waves` is `None` when the plan has a dependency cycle.
pub fn check_markers(plan: &Plan, waves: Option<usize>, errors: &mut Vec<String>) {
    for (i, m) in plan.markers.iter().enumerate() {
        let n = i + 1;
        if m.text.trim().is_empty() {
            errors.push(format!("Marker {n} has no text"));
        }
        if !MARKER_COLORS.contains(&m.color.as_str()) {
            errors.push(format!(
                "Marker {n} has unknown color \"{}\" (use {})",
                m.color,
                MARKER_COLORS.join(", ")
            ));
        }
        if m.after_wave == 0 {
            errors.push(format!("Marker {n}: afterWave must be at least 1"));
        } else if let Some(count) = waves {
            if m.after_wave as usize > count {
                errors.push(format!(
                    "Marker {n}: afterWave {} exceeds the number of waves ({count})",
                    m.after_wave
                ));
            }
        }
    }
}

#[cfg(test)]
#[path = "markers_tests.rs"]
mod tests;
