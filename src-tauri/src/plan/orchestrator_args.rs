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
    let extra = match (&agent.provider, file.parent()) {
        (Provider::Claude | Provider::Antigravity, Some(dir)) => {
            vec!["--add-dir".into(), dir.to_string_lossy().to_string()]
        }
        _ => vec![],
    };
    if agent.instructions_args.is_some() {
        return (
            Vars {
                prompt,
                file: Some(path),
                effort: None,
            },
            extra,
        );
    }
    let read = format!("Przeczytaj i stosuj instrukcje z pliku {path}.");
    let full = match prompt {
        Some(p) => format!("{read} {p}"),
        None => read,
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
    /// None = the agent from Settings → Orchestrator.
    #[serde(default)]
    pub agent_id: Option<String>,
    /// None = the level from Settings (when the chosen agent is the Settings one) or its default.
    #[serde(default)]
    pub effort: Option<String>,
    /// Plan this orchestrator is working on (e.g. "Close wave"); None for general sessions.
    #[serde(default)]
    pub plan_id: Option<String>,
    pub cols: u16,
    pub rows: u16,
}

/// Agent, level and optional plan for one start; `None` fields fall back to Settings.
#[derive(Clone, Copy, Default)]
pub struct Pick<'a> {
    pub agent_id: Option<&'a str>,
    pub effort: Option<&'a str>,
    pub plan_id: Option<&'a str>,
}

/// The agent to start and its level: the pick, else Settings. A level the agent does not
/// offer is dropped; a switched-off agent or level is refused.
pub fn resolve_agent<'a>(
    cfg: &'a crate::config::AppConfig,
    pick: Pick,
) -> Result<(&'a AgentProfile, Option<String>), String> {
    let id = pick.agent_id.unwrap_or(&cfg.orchestrator.agent_id);
    let wanted = match pick.effort {
        Some(e) => Some(e.to_string()),
        None if id == cfg.orchestrator.agent_id => cfg.orchestrator.effort.clone(),
        None => None,
    };
    let agent = cfg.agent_to_start(id, wanted.as_deref())?;
    let effort = wanted
        .filter(|e| agent.efforts.contains(e))
        .or_else(|| agent.active_default());
    Ok((agent, effort))
}
