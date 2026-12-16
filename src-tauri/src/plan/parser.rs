//! Reads the plan format the orchestrator writes (see resources/orchestrator-default.md).
//! Tolerant: Polish keywords work too, unknown lines are ignored.

use std::sync::OnceLock;

use regex::Regex;

use super::model::{Plan, PlanStep};

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("valid regex"))
}

fn step_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"^\s*[-*]\s+\[([ xX])\]\s+\*\*(?:Step|Krok)\s+(\d+):?\*\*:?\s*(.*)$",
    )
}

fn field_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"^\s*[-*]\s+\*([^*:]+):?\*:?\s*(.*)$")
}

fn ticks_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"`([^`]+)`")
}

fn header(line: &str, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| {
        let rest = line.strip_prefix(k)?.trim();
        (!rest.is_empty()).then(|| rest.to_string())
    })
}

/// Title before " — ", files in backticks after it (or path-like backticks anywhere).
fn split_step(text: &str) -> (String, Vec<String>) {
    let (title, tail) = match text.rfind(" — ") {
        Some(i) => (&text[..i], Some(&text[i + " — ".len()..])),
        None => (text, None),
    };
    let ticks = |s: &str| -> Vec<String> {
        ticks_re()
            .captures_iter(s)
            .map(|c| c[1].trim().to_string())
            .collect()
    };
    let files = match tail {
        Some(t) => ticks(t),
        None => ticks(text)
            .into_iter()
            .filter(|f| f.contains('/'))
            .collect(),
    };
    (title.trim().to_string(), files)
}

fn numbers(value: &str) -> Vec<u32> {
    value
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

fn unticked(value: &str) -> String {
    value.trim().trim_matches('`').trim().to_string()
}

fn apply_field(step: &mut PlanStep, key: &str, value: &str) {
    match key.trim().to_lowercase().as_str() {
        "agent" => step.agent_id = Some(unticked(value)).filter(|a| !a.is_empty()),
        "depends on" | "zależy od" | "zalezy od" => step.depends_on = numbers(value),
        "verify" | "weryfikacja" => step.verify = Some(unticked(value)).filter(|v| !v.is_empty()),
        _ => {}
    }
}

pub fn parse_plan(content: &str, slug: &str, file: &str) -> Plan {
    let mut plan = Plan {
        slug: slug.into(),
        file: file.into(),
        title: slug.into(),
        ..Plan::default()
    };
    let mut in_code = false;
    let mut handoff: Option<Vec<&str>> = None;
    let mut handoff_done = false;
    for line in content.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if line.starts_with("## ") {
            if handoff.is_some() {
                handoff_done = true;
            } else if line
                .trim_start_matches('#')
                .trim()
                .eq_ignore_ascii_case("handoff")
            {
                handoff = Some(Vec::new());
                continue;
            }
        }
        if let (Some(h), false) = (handoff.as_mut(), handoff_done) {
            h.push(line);
            continue;
        }
        if let Some(t) = header(line, &["# Task:", "# Zadanie:"]) {
            plan.title = t;
        } else if let Some(s) = header(line, &["Status:"]) {
            plan.status = s.to_uppercase();
        } else if let Some(b) = header(line, &["Target Branch:", "Gałąź docelowa:"]) {
            plan.target_branch = Some(unticked(&b));
        } else if let Some(c) = step_re().captures(line) {
            let (title, files) = split_step(&c[3]);
            plan.steps.push(PlanStep {
                number: c[2].parse().unwrap_or(0),
                title,
                done: &c[1] != " ",
                files,
                ..PlanStep::default()
            });
        } else if let (Some(c), Some(step)) = (field_re().captures(line), plan.steps.last_mut()) {
            apply_field(step, &c[1], &c[2]);
        }
    }
    plan.handoff = handoff
        .map(|h| h.join("\n").trim().to_string())
        .filter(|h| !h.is_empty());
    plan
}

#[cfg(test)]
#[path = "parser_tests.rs"]
mod tests;
