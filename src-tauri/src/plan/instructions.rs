//! The orchestrator instructions text: the only contract 2O has with the models.

use std::path::Path;

use super::repos::{plan_repos, repo_dir};
use crate::config::AgentProfile;

pub struct InstructionVars<'a> {
    pub agents: &'a [AgentProfile],
    pub project_name: &'a str,
    pub project_path: &'a Path,
    pub today: &'a str,
    pub check_command: &'a str,
}

/// "- `id` — Label — levels: low, medium (default medium) — use for: …"
pub fn agent_line(a: &AgentProfile) -> String {
    let mut line = format!("- `{}` — {}", a.id, a.label);
    if !a.efforts.is_empty() {
        line += &format!(" — levels: {}", a.efforts.join(", "));
        if let Some(d) = &a.default_effort {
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

/// `"<exe>" --check-plan "<plan file>" --config "<config.json>"` with forward slashes.
pub fn check_command(exe: &Path, config: &Path) -> String {
    format!(
        "`\"{}\" --check-plan \"<ścieżka planu>\" --config \"{}\"`",
        slashes(exe),
        slashes(config)
    )
}

pub fn render_instructions(template: &str, v: &InstructionVars) -> String {
    let table: Vec<String> = v.agents.iter().map(agent_line).collect();
    template
        .replace("{agents_table}", &table.join("\n"))
        .replace("{project_name}", v.project_name)
        .replace("{today}", v.today)
        .replace("{repos}", &repos_list(v.project_path))
        .replace("{check_command}", v.check_command)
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
