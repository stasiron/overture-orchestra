//! The orchestrator session: an agent started with 2O's instructions for the project.

use std::path::{Path, PathBuf};

use super::instructions::{
    date_utc, render_instructions_with_glossary, InstructionVars, SkillsPolicy,
};
use super::instructions_glossary::GLOSSARY_FILE;
use crate::command::{self, assigns_ids, conversation_args, CommandSpec, ConversationMode, Vars};
use crate::config::{AgentProfile, AppConfig};
use crate::launch::session_skills::resolve_session;
use crate::launch::{add_agent_settings, manual_meta};
use crate::pty::{now_ms, SessionInfo, SessionKind, SessionManager};
use crate::usage::UsagePaths;

pub const ORCHESTRATOR_TITLE: &str = "Orchestrator";

/// Where the instructions file goes and how the orchestrator checks its plan.
pub struct OrchestratorEnv<'a> {
    pub data_dir: &'a Path,
    /// See `instructions::check_command`.
    pub check_command: &'a str,
    /// The user's home folder, for user-level skills (`skills::home_dir`).
    pub home: Option<&'a Path>,
}

/// Writes `<data>/orchestrator/<project id>.md` and starts the orchestrator agent in the project.
pub fn start_orchestrator(
    cfg: &AppConfig,
    sessions: &SessionManager,
    usage: &UsagePaths,
    env: &OrchestratorEnv,
    req: &OrchestratorRequest,
) -> Result<SessionInfo, String> {
    let prompt = req.prompt.as_deref();
    let pick = Pick {
        agent_id: req.agent_id.as_deref(),
        effort: req.effort.as_deref(),
        plan_id: req.plan_id.as_deref(),
    };
    let (mut spec, mut meta) = plan_orchestrator(
        cfg,
        env,
        &req.project_id,
        (prompt, pick),
        now_ms(),
        &command::build,
    )?;
    add_agent_settings(cfg, &mut spec, &mut meta, usage);
    sessions
        .start(spec, meta, req.cols, req.rows, None)
        .map_err(|e| e.to_string())
}

type Build<'a> =
    &'a dyn Fn(&AgentProfile, &Vars, &Path) -> Result<CommandSpec, command::CommandError>;

use super::orchestrator_args::resolve_agent;
pub use super::orchestrator_args::{orchestrator_vars, OrchestratorRequest, Pick};

pub fn plan_orchestrator(
    cfg: &AppConfig,
    env: &OrchestratorEnv,
    project_id: &str,
    (prompt, pick): (Option<&str>, Pick),
    now: u64,
    build: Build,
) -> Result<(CommandSpec, SessionInfo), String> {
    let project = cfg
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| format!("Project not found: {project_id}"))?;
    let (agent, effort) = resolve_agent(cfg, pick)?;
    let enabled: Vec<AgentProfile> = cfg.enabled_agents().cloned().collect();
    let today = date_utc(now);
    let project_path = Path::new(&project.path);
    let skills = crate::skills::catalog(env.home, project_path);
    let entries = crate::skills::inventory::inventory(env.home, Some(project_path));
    let orch_dir = env.data_dir.join("orchestrator");
    let glossary_file = orch_dir.join(GLOSSARY_FILE);
    let vars = InstructionVars {
        agents: &enabled,
        project_name: &project.name,
        project_path,
        today: &today,
        check_command: env.check_command,
        skills: &skills,
        policy: Some(SkillsPolicy {
            entries: &entries,
            rules: &cfg.skill_rules,
            project_id: Some(&project.id),
        }),
        glossary_path: Some(&glossary_file),
    };
    let (text, glossary) =
        render_instructions_with_glossary(&cfg.orchestrator.instructions_template, &vars);
    let file: PathBuf = orch_dir.join(format!("{project_id}.md"));
    std::fs::create_dir_all(&orch_dir).map_err(|e| e.to_string())?;
    if let Some(glossary) = glossary {
        std::fs::write(&glossary_file, glossary).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, text).map_err(|e| e.to_string())?;
    let resolved = resolve_session(cfg, env.home, project, agent, None, None, prompt);
    let (mut vars, extra) = orchestrator_vars(agent, &file, prompt);
    if !resolved.mode_sentences.is_empty() {
        let tail = resolved.mode_sentences.join(" ");
        vars.prompt = Some(match vars.prompt {
            Some(p) => format!("{p} {tail}"),
            None => tail,
        });
    }
    vars.effort = effort;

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
    meta.plan_id = pick.plan_id.map(String::from);
    meta.skills = resolved.choice;
    meta.title = ORCHESTRATOR_TITLE.into();
    meta.has_history = vars.prompt.is_some();
    meta.conversation_id = new_id;
    if vars.effort.is_some() {
        meta.effort = vars.effort.clone();
    }
    Ok((spec, meta))
}

#[cfg(test)]
#[path = "orchestrator_pick_tests.rs"]
mod pick_tests;
#[cfg(test)]
#[path = "orchestrator_tests.rs"]
mod tests;
