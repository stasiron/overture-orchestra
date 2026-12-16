//! The orchestrator instructions text: the only contract 2O has with the models.

use crate::config::{AgentProfile, Tier};

fn tier(t: &Tier) -> &'static str {
    match t {
        Tier::Light => "light",
        Tier::Medium => "medium",
        Tier::Heavy => "heavy",
    }
}

pub fn render_instructions(
    template: &str,
    agents: &[AgentProfile],
    project_name: &str,
    today: &str,
) -> String {
    let table: Vec<String> = agents
        .iter()
        .map(|a| format!("- `{}` — {} — {}", a.id, a.label, tier(&a.tier)))
        .collect();
    template
        .replace("{agents_table}", &table.join("\n"))
        .replace("{project_name}", project_name)
        .replace("{today}", today)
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
