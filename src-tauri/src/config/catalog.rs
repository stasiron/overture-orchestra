//! Default agent profiles (checked with `claude --help`, `agy --help`, `agy models` on 2026-12-16).

use super::model::*;

pub(super) fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Levels of `claude --effort`. The profiles use the aliases `opus` and `sonnet`, so Claude Code picks the newest
/// model it knows: Opus 5.6 and Sonnet 5.6 need Claude Code 2.1.354 (code.claude.com/docs/en/model-config).
pub const CLAUDE_EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

fn claude_agent(
    id: &str,
    label: &str,
    model: &str,
    effort: &str,
    color: &str,
    use_for: &str,
) -> AgentProfile {
    AgentProfile {
        id: id.into(),
        label: label.into(),
        provider: Provider::Claude,
        command: "claude".into(),
        args: strings(&["--model", "{model}", "--effort", "{effort}", "{prompt}"]),
        instructions_args: Some(strings(&["--append-system-prompt-file", "{file}"])),
        color: color.into(),
        model: Some(model.into()),
        efforts: strings(&CLAUDE_EFFORTS),
        default_effort: Some(effort.into()),
        use_for: use_for.into(),
        ..Default::default()
    }
}

/// Antigravity puts the level into the model id (`agy models`: gemini-4-neon-high, …).
fn gemini_agent(
    id: &str,
    label: &str,
    model: &str,
    efforts: &[&str],
    color: &str,
    default_effort: &str,
    use_for: &str,
) -> AgentProfile {
    AgentProfile {
        id: id.into(),
        label: label.into(),
        provider: Provider::Antigravity,
        command: "agy".into(),
        args: strings(&["--model", "{model}-{effort}", "-i", "{prompt}"]),
        instructions_args: None,
        color: color.into(),
        model: Some(model.into()),
        efforts: strings(efforts),
        default_effort: Some(default_effort.into()),
        use_for: use_for.into(),
        ..Default::default()
    }
}

/// Google's own examples (antigravity.google/docs/models, blog.google "Introducing Gemini Helium").
const NEON_USE: &str = "Hard multi-step work that needs deep reasoning at every step: designing a system from scratch, concurrency and race-condition bugs, migrations across many modules or repositories.";
const HELIUM_USE: &str = "Fast, well-scoped execution: package upgrades, deduplication, boilerplate, unit tests for well-defined functions, doc updates, quick scripts, scoped bug fixes, UI iteration, codebase investigation.";

pub fn default_agents() -> Vec<AgentProfile> {
    let four = ["low", "medium", "high", "xhigh"];
    vec![
        claude_agent(
            "claude-sonnet",
            "Claude Sonnet",
            "sonnet",
            "medium",
            "#D97757",
            "Everyday features, fixes, tests, UI and docs.",
        ),
        claude_agent(
            "claude-opus",
            "Claude Opus",
            "opus",
            "high",
            "#B4532A",
            "Architecture, hard bugs, security, data migrations, reviews and merges.",
        ),
        gemini_agent(
            "gemini-neon",
            "Gemini Neon",
            "gemini-4-neon",
            &four,
            "#4285F4",
            "medium",
            NEON_USE,
        ),
        gemini_agent(
            "gemini-carbon",
            "Gemini Carbon",
            "gemini-4-carbon",
            &four[..3],
            "#5C7A99",
            "medium",
            "Like Gemini Neon (deep reasoning at every step), without the xhigh level.",
        ),
        gemini_agent(
            "gemini-helium",
            "Gemini Helium",
            "gemini-helium",
            &four,
            "#8AB4F8",
            "high",
            HELIUM_USE,
        ),
        gemini_agent(
            "gemini-hydrogen",
            "Gemini Hydrogen",
            "gemini-4-hydrogen",
            &four,
            "#7FB3FF",
            "medium",
            "Fallback when Gemini Helium is unavailable.",
        ),
    ]
}
