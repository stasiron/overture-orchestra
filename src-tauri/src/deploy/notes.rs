//! What the orchestrator wrote about deployments in the plans' `notes`.

use super::model::NoteExcerpt;
use crate::plan::Plan;

const WORDS: [&str; 10] = [
    "wdro",
    "deploy",
    "release",
    "produkc",
    "production",
    "staging",
    "rollback",
    "vercel",
    "cofni",
    "wydani",
];

/// Lines (and sentences of long lines) of each plan's notes that mention deployments.
pub fn extract_notes(plans: &[Plan]) -> Vec<NoteExcerpt> {
    let mut out = Vec::new();
    for p in plans {
        for line in p.notes.lines() {
            for part in line.split_inclusive(". ") {
                let part = part.trim().trim_start_matches(['-', '*', ' ']);
                let lower = part.to_lowercase();
                if !part.is_empty() && WORDS.iter().any(|w| lower.contains(w)) {
                    out.push(NoteExcerpt {
                        plan_id: p.id.clone(),
                        plan_title: p.title.clone(),
                        line: part.to_string(),
                    });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(id: &str, notes: &str) -> Plan {
        Plan {
            id: id.into(),
            title: format!("Plan {id}"),
            notes: notes.into(),
            ..Plan::default()
        }
    }

    #[test]
    fn finds_deployment_lines_in_polish_and_english() {
        let plans = [
            plan("a", "Krok 2 gotowy. Wdrożono na staging 12.12. Ryzyko: brak testów.\n- Deployed v1.2 to production"),
            plan("b", ""),
            plan("c", "Nothing about it.\nCofnięcie produkcji do abc123 po błędzie"),
        ];
        let notes = extract_notes(&plans);
        let lines: Vec<(&str, &str)> = notes
            .iter()
            .map(|n| (n.plan_id.as_str(), n.line.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                ("a", "Wdrożono na staging 12.12."),
                ("a", "Deployed v1.2 to production"),
                ("c", "Cofnięcie produkcji do abc123 po błędzie"),
            ]
        );
    }
}
