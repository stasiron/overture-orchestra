//! Splitting out the "Słowniczek" section from the orchestrator instructions template
//! using the exact same boundaries as `parseGlossary` in `src/lib/logic/glossary.ts`.

use std::path::Path;

use super::instructions::slashes;

pub const GLOSSARY_FILE: &str = "glossary.md";

fn is_glossary_heading(line: &str) -> bool {
    line.trim()
        .trim_start_matches('#')
        .trim_start()
        .starts_with("Słowniczek")
}

/// Replaces the "Słowniczek" section with a one-line pointer to `glossary_path`.
/// Returns `(rendered_template, extracted_glossary)`. Templates without a glossary
/// section are returned unchanged with `None`.
pub fn replace_glossary(template: &str, glossary_path: &Path) -> (String, Option<String>) {
    let lines: Vec<&str> = template
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let Some(start) = lines.iter().position(|l| is_glossary_heading(l)) else {
        return (template.to_string(), None);
    };

    let mut end = lines.len();
    for (i, line) in lines.iter().enumerate().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("- ") || trimmed.ends_with(':') {
            continue;
        }
        end = i;
        break;
    }

    let glossary = format!("{}\n", lines[start..end].join("\n").trim_end());
    let pointer = format!(
        "Słowniczek pojęć 2O jest w pliku {}; przeczytaj go tylko, gdy człowiek użyje pojęcia z 2O, którego nie znasz.",
        slashes(glossary_path)
    );

    let mut out: Vec<&str> = Vec::with_capacity(start + (lines.len() - end) + 2);
    out.extend_from_slice(&lines[..start]);
    out.push(&pointer);
    if end < lines.len() {
        if end > start + 1 && lines[end - 1].trim().is_empty() {
            out.push("");
        }
        out.extend_from_slice(&lines[end..]);
    }
    (out.join("\n"), Some(glossary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_without_glossary_is_unchanged() {
        let tpl = "Intro\n\n1. First rule.\n2. Second rule.\n";
        let (rendered, glossary) = replace_glossary(tpl, Path::new("C:/d/glossary.md"));
        assert_eq!(rendered, tpl);
        assert!(glossary.is_none());
    }

    #[test]
    fn extracts_groups_and_keeps_text_after_glossary() {
        let tpl = "Before.\r\n\r\n## Słowniczek:\r\nGroup A:\r\n- term — desc;\r\n- no sep line\r\n\r\nGroup B:\r\n- other – desc2;\r\n\r\nAfter glossary.\r\nMore text.\r\n";
        let (rendered, glossary) =
            replace_glossary(tpl, Path::new(r"C:\data\orchestrator\glossary.md"));
        let g = glossary.expect("glossary extracted");
        assert!(g.starts_with("## Słowniczek:\nGroup A:\n- term — desc;\n"));
        assert!(g.contains("Group B:\n- other – desc2;\n"));
        assert!(!g.contains("After glossary."));
        assert_eq!(
            rendered,
            "Before.\n\nSłowniczek pojęć 2O jest w pliku C:/data/orchestrator/glossary.md; przeczytaj go tylko, gdy człowiek użyje pojęcia z 2O, którego nie znasz.\n\nAfter glossary.\nMore text.\n"
        );
    }

    #[test]
    fn default_template_keeps_sections_1_to_9_and_shrinks_by_40_percent() {
        use super::super::instructions::{
            agent_line, render_instructions_with_glossary, repos_list, InstructionVars,
        };
        use crate::config::{defaults::default_config, Provider};
        use crate::skills::{ProviderSkills, Skill};

        let c = default_config();
        let dir = tempfile::tempdir().unwrap();
        let gpath = dir.path().join("glossary.md");
        let desc = "Use this skill whenever the user needs help with complex workflows and tasks across the codebase, checking types, running tests, and verifying results carefully before finishing every single task now.";
        let sample = (0..60)
            .map(|i| Skill {
                name: format!("skill-{i}"),
                description: desc.into(),
            })
            .collect::<Vec<_>>();
        let (agents_txt, raw_skills) = (
            c.agents
                .iter()
                .map(agent_line)
                .collect::<Vec<_>>()
                .join("\n"),
            sample
                .iter()
                .map(|s| format!("   - `{}` — {}", s.name, s.description))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let prov = [ProviderSkills {
            provider: Provider::Antigravity,
            skills: sample,
        }];
        let tpl = &c.orchestrator.instructions_template;
        let before = tpl
            .replace("{agents_table}", &agents_txt)
            .replace("{project_name}", "PG")
            .replace("{today}", "2026-12-16")
            .replace("{repos}", &repos_list(dir.path()))
            .replace("{check_command}", "CHECK")
            .replace("{skills}", &raw_skills);
        let vars = InstructionVars {
            agents: &c.agents,
            project_name: "PG",
            project_path: dir.path(),
            today: "2026-12-16",
            check_command: "CHECK",
            skills: &prov,
            policy: None,
            glossary_path: Some(&gpath),
        };
        let (after, glossary) = render_instructions_with_glossary(tpl, &vars);
        let g = glossary.expect("default template has glossary");
        assert!(g.contains("Plany i kroki:") && g.contains("local-coder"));
        assert!(!after.contains("Plany i kroki:") && after.contains("glossary.md;"));
        for n in 1..=9 {
            assert!(after.contains(&format!("\n{n}. ")), "missing section {n}");
        }
        let ratio = after.len() * 100 / before.len();
        assert!(ratio <= 60, "before={} after={}", before.len(), after.len());
    }
}
