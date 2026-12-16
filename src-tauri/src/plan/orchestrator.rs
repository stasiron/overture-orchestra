//! The orchestrator session: an agent started with 2O's instructions for the project.

use std::path::{Path, PathBuf};

use super::instructions::{date_utc, render_instructions};
use crate::command::{self, assigns_ids, conversation_args, CommandSpec, ConversationMode, Vars};
use crate::config::{AgentProfile, AppConfig, Provider};
use crate::launch::{add_status_line, manual_meta};
use crate::pty::{now_ms, SessionInfo, SessionKind, SessionManager};
use crate::usage::UsagePaths;

pub const ORCHESTRATOR_TITLE: &str = "Orchestrator";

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

/// Writes `<data>/orchestrator/<project id>.md` and starts the orchestrator agent in the project.
pub fn start_orchestrator(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    data_dir: &Path,
    req: &OrchestratorRequest,
) -> Result<SessionInfo, String> {
    let prompt = req.prompt.as_deref();
    let (mut spec, meta) = plan_orchestrator(
        cfg,
        data_dir,
        &req.project_id,
        prompt,
        now_ms(),
        &command::build,
    )?;
    add_status_line(&mut spec, meta.provider.as_ref(), usage.settings.as_deref());
    sessions
        .start(spec, meta, req.cols, req.rows, None)
        .map_err(|e| e.to_string())
}

type Build<'a> =
    &'a dyn Fn(&AgentProfile, &Vars, &Path) -> Result<CommandSpec, command::CommandError>;

pub fn plan_orchestrator(
    cfg: &AppConfig,
    data_dir: &Path,
    project_id: &str,
    prompt: Option<&str>,
    now: u64,
    build: Build,
) -> Result<(CommandSpec, SessionInfo), String> {
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| format!("Project not found: {project_id}"))?;
    let agent_id = &cfg.orchestrator.agent_id;
    let agent = cfg
        .agents
        .iter()
        .find(|a| &a.id == agent_id)
        .ok_or_else(|| format!("Agent not found: {agent_id}"))?;
    let text = render_instructions(
        &cfg.orchestrator.instructions_template,
        &cfg.agents,
        &project.name,
        &date_utc(now),
    );
    let file: PathBuf = data_dir
        .join("orchestrator")
        .join(format!("{project_id}.md"));
    std::fs::create_dir_all(data_dir.join("orchestrator")).map_err(|e| e.to_string())?;
    std::fs::write(&file, text).map_err(|e| e.to_string())?;
    let (mut vars, extra) = orchestrator_vars(agent, &file, prompt);
    vars.effort = cfg.orchestrator.effort.clone();

    let mut spec = build(agent, &vars, Path::new(&project.path)).map_err(|e| e.to_string())?;
    let new_id = assigns_ids(&agent.provider).then(|| uuid::Uuid::new_v4().to_string());
    spec.args.extend(conversation_args(
        &agent.provider,
        &ConversationMode::New,
        new_id.as_deref(),
    ));
    spec.args.extend(extra);
    let mut meta = manual_meta(project, Some(agent));
    meta.kind = SessionKind::Orchestrator;
    meta.title = ORCHESTRATOR_TITLE.into();
    meta.has_history = vars.prompt.is_some();
    meta.conversation_id = new_id;
    if vars.effort.is_some() {
        meta.effort = vars.effort.clone();
    }
    Ok((spec, meta))
}

#[cfg(test)]
#[path = "orchestrator_tests.rs"]
mod tests;
