//! Default agent profiles (checked with `claude --help`, `agy --help`, `agy models` on 2026-12-16).

use super::model::*;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Levels of `claude --effort` (Claude Code 2.1.332).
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
    }
}

/// Antigravity puts the level into the model id (`agy models`: gemini-4-neon-high, …).
fn gemini_agent(id: &str, label: &str, model: &str, efforts: &[&str], color: &str) -> AgentProfile {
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
        default_effort: Some("medium".into()),
        use_for: String::new(),
    }
}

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
        ),
        gemini_agent(
            "gemini-carbon",
            "Gemini Carbon",
            "gemini-4-carbon",
            &four[..3],
            "#5C7A99",
        ),
        gemini_agent(
            "gemini-hydrogen",
            "Gemini Hydrogen",
            "gemini-4-hydrogen",
            &four,
            "#7FB3FF",
        ),
    ]
}
