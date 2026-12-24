//! The orchestrator instructions text: the only contract 2O has with the models.

use std::path::Path;

use super::instructions_glossary::replace_glossary;
pub use super::instructions_skills::{skills_list_with, SkillsPolicy};
use super::repos::{plan_repos, repo_dir};
use crate::config::AgentProfile;
use crate::skills::ProviderSkills;

pub const MAX_SKILL_DESC: usize = 90;

/// Shortens a skill description to at most 90 chars on a word boundary (UTF-8 / Polish safe).
pub fn shorten_desc(text: &str) -> String {
    let text = text.trim();
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= MAX_SKILL_DESC {
        return text.to_string();
    }
    let limit = MAX_SKILL_DESC - 1;
    let cut = if chars[limit].is_whitespace() {
        limit
    } else {
        chars[..limit]
            .iter()
            .rposition(|c| c.is_whitespace())
            .unwrap_or(limit)
    };
    let prefix: String = chars[..cut].iter().collect();
    format!("{}…", prefix.trim_end())
}

pub struct InstructionVars<'a> {
    pub agents: &'a [AgentProfile],
    pub project_name: &'a str,
    pub project_path: &'a Path,
    pub today: &'a str,
    pub check_command: &'a str,
    pub skills: &'a [ProviderSkills],
    pub policy: Option<SkillsPolicy<'a>>,
    pub glossary_path: Option<&'a Path>,
}

/// "- `id` — Label — levels: low, medium (default medium) — use for: …"; switched-off levels are left out.
pub fn agent_line(a: &AgentProfile) -> String {
    let mut line = format!("- `{}` — {}", a.id, a.label);
    let levels = a.active_efforts();
    if !levels.is_empty() {
        line += &format!(" — levels: {}", levels.join(", "));
        if let Some(d) = a.active_default() {
            line += &format!(" (default {d})");
        }
    }
    if !a.use_for.trim().is_empty() {
        line += &format!(" — use for: {}", a.use_for.trim());
    }
    line
}

pub fn slashes(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// One line per repository that may hold plans: the project folder and its submodules.
pub fn repos_list(project: &Path) -> String {
    plan_repos(project)
        .iter()
        .map(|r| {
            let path = slashes(&repo_dir(project, r));
            match r.as_str() {
                "" => format!("   - `{path}` — folder projektu"),
                sub => format!("   - `{path}` — submoduł `{sub}`"),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Skills per provider that has agents: "   Claude (agenci `a`, `b`):" then "   - `name` — description".
pub fn skills_list(skills: &[ProviderSkills], agents: &[AgentProfile]) -> String {
    skills_list_with(skills, agents, None)
}

/// `"<exe>" --check-plan "<plan file>" --config "<config.json>"` with forward slashes.
pub fn check_command(exe: &Path, config: &Path) -> String {
    format!(
        "`\"{}\" --check-plan \"<ścieżka planu>\" --config \"{}\"`",
        slashes(exe),
        slashes(config)
    )
}

pub fn render_instructions_with_glossary(
    template: &str,
    v: &InstructionVars,
) -> (String, Option<String>) {
    let (body, glossary) = match v.glossary_path {
        Some(path) => replace_glossary(template, path),
        None => (template.to_string(), None),
    };
    let table: Vec<String> = v.agents.iter().map(agent_line).collect();
    let rendered = body
        .replace("{agents_table}", &table.join("\n"))
        .replace("{project_name}", v.project_name)
        .replace("{today}", v.today)
        .replace("{repos}", &repos_list(v.project_path))
        .replace("{check_command}", v.check_command)
        .replace(
            "{skills}",
            &skills_list_with(v.skills, v.agents, v.policy.as_ref()),
        );
    (rendered, glossary)
}

pub fn render_instructions(template: &str, v: &InstructionVars) -> String {
    render_instructions_with_glossary(template, v).0
}

/// UTC date of a moment, "YYYY-MM-DD".
pub fn date_utc(ms: u64) -> String {
    let days = (ms / 86_400_000) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
#[path = "instructions_tests.rs"]
mod tests;

#[cfg(test)]
#[test]
fn shortens_polish_description_on_word_boundary() {
    let src = "Bardzo długi opis żółtej gęśli i jaźni, który ma sprawdzać cięcie tekstu dokładnie na granicy słowa bez psucia znaków";
    let short = shorten_desc(src);
    assert!(short.ends_with('…') && short.chars().count() <= 90);
    let body = short.trim_end_matches('…');
    assert!(src.starts_with(body) && src[body.len()..].starts_with(' '));
}
