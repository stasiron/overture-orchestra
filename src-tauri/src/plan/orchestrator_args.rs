//! How the instructions reach the orchestrator agent: a flag, or a sentence in its prompt.

use std::path::Path;

use crate::command::Vars;
use crate::config::{AgentProfile, Provider};

/// Prompt and extra flags: profiles without an instructions flag get the file in the prompt
/// (Antigravity also gets its folder added to the workspace so it may read it).
pub fn orchestrator_vars(
    agent: &AgentProfile,
    file: &Path,
    prompt: Option<&str>,
) -> (Vars, Vec<String>) {
    let prompt = prompt
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(String::from);
    let path = file.to_string_lossy().to_string();
    if agent.instructions_args.is_some() {
        return (
            Vars {
                prompt,
                file: Some(path),
                effort: None,
            },
            vec![],
        );
    }
    let read = format!("Przeczytaj i stosuj instrukcje z pliku {path}.");
    let full = match prompt {
        Some(p) => format!("{read} {p}"),
        None => read,
    };
    let extra = match (&agent.provider, file.parent()) {
        (Provider::Antigravity, Some(dir)) => {
            vec!["--add-dir".into(), dir.to_string_lossy().to_string()]
        }
        _ => vec![],
    };
    (
        Vars {
            prompt: Some(full),
            file: None,
            effort: None,
        },
        extra,
    )
}

/// Writes `<data>/orchestrator/<project id>.md` and starts the orchestrator agent in the project.
#[derive(serde::Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OrchestratorRequest {
    pub project_id: String,
    pub prompt: Option<String>,
    pub cols: u16,
    pub rows: u16,
}
