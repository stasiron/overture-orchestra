//! Resolving which skills and plugin modes a session starts with, plus prompt helpers.

use std::path::Path;

use crate::config::{AgentProfile, AppConfig, Project, Provider, SkillChoice, SkillState};
use crate::plan::PlanStep;
use crate::skills::effective::{effective_entries, Session};
use crate::skills::inventory::Entry;
use crate::skills::plugins::{modes_of, skill_of};
use crate::skills::step_choices;
use crate::usage::UsagePaths;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionSkills {
    /// Only non-default states and modes; stored in `SessionInfo.skills`.
    pub choice: SkillChoice,
    /// Step skills with anything resolved to `off` removed.
    pub prompt_skills: Vec<String>,
    /// Always-on mode sentences for Antigravity task and orchestrator prompts.
    pub mode_sentences: Vec<String>,
}

/// Leading `/<skill>` or `/<plugin>:<skill>` command in a prompt, without `/`.
pub fn slash_skill(prompt: Option<&str>) -> Option<&str> {
    let rest = prompt?.trim_start().strip_prefix('/')?;
    let token = rest.split_whitespace().next()?;
    (!token.is_empty()).then_some(token)
}

/// One sentence per active always-on mode for Antigravity (empty for other providers or `off`).
pub fn antigravity_mode_sentences(provider: &Provider, choice: &SkillChoice) -> Vec<String> {
    if *provider != Provider::Antigravity {
        return vec![];
    }
    choice
        .modes
        .iter()
        .filter(|(id, level)| {
            level.as_str() != "off" && choice.states.get(*id) != Some(&SkillState::Off)
        })
        .filter_map(|(id, level)| {
            let modes = modes_of(id)?;
            Some(format!(
                "Przez całe zadanie stosuj skill `{}`, poziom {level}.",
                modes.skill
            ))
        })
        .collect()
}

fn find_entry<'a>(entries: &'a [Entry], name: &str) -> Option<&'a Entry> {
    entries.iter().find(|e| e.id == name).or_else(|| {
        entries
            .iter()
            .find(|e| e.has_skill(name) || skill_of(&e.id) == Some(name))
    })
}

/// Resolves skills, plugin modes, filtered step skills and Antigravity mode sentences for one session.
pub fn resolve_session(
    cfg: &AppConfig,
    home: Option<&Path>,
    project: &Project,
    agent: &AgentProfile,
    step: Option<&PlanStep>,
    board: Option<SkillChoice>,
    prompt: Option<&str>,
) -> SessionSkills {
    let session = Session {
        project: Some(project),
        agent: Some(agent),
        step,
        board: board.clone(),
    };
    let rows = effective_entries(cfg, home, session);
    let mut choice = SkillChoice::default();
    let mut entries = Vec::with_capacity(rows.len());
    for (entry, eff) in rows {
        if let Some(s) = eff.state {
            choice.states.insert(eff.id.clone(), s);
        }
        if let Some(l) = eff.level {
            choice.modes.insert(eff.id.clone(), l);
        }
        entries.push(entry);
    }
    // An explicit slash command (e.g. `/understand`) wins over an `off` rule or built-in default.
    if let Some(entry) = slash_skill(prompt).and_then(|cmd| find_entry(&entries, cmd)) {
        if choice.states.get(&entry.id) == Some(&SkillState::Off) {
            choice.states.insert(entry.id.clone(), SkillState::On);
        }
    }
    let prompt_skills = step.map_or(vec![], |s| {
        s.skills
            .iter()
            .filter(|name| match find_entry(&entries, name) {
                Some(e) => choice.states.get(&e.id) != Some(&SkillState::Off),
                None => board.as_ref().and_then(|b| b.states.get(*name)) != Some(&SkillState::Off),
            })
            .cloned()
            .collect()
    });
    let mode_sentences = antigravity_mode_sentences(&agent.provider, &choice);
    SessionSkills {
        choice,
        prompt_skills,
        mode_sentences,
    }
}

/// Reads the human's board choice for one plan step from `<data>/step-skills.json`.
pub fn step_board_choice(
    usage: &UsagePaths,
    project_id: &str,
    plan_id: &str,
    step: u32,
) -> Option<SkillChoice> {
    let file = usage.data_dir()?.join(step_choices::FILE);
    step_choices::find(&file, project_id, plan_id, step)
}

/// Convenience resolver when the caller has project/agent ids (e.g. step continuation, git fix).
pub fn resolve_choice_by_ids(
    cfg: &AppConfig,
    home: Option<&Path>,
    usage: &UsagePaths,
    project_id: &str,
    agent_id: Option<&str>,
    plan_step: Option<(&str, &PlanStep)>,
) -> SkillChoice {
    let Some(project) = cfg.projects.iter().find(|p| p.id == project_id) else {
        return SkillChoice::default();
    };
    let Some(agent) = agent_id.and_then(|id| cfg.agents.iter().find(|a| a.id == id)) else {
        return SkillChoice::default();
    };
    let (step, board) = match plan_step {
        Some((plan_id, s)) => (Some(s), step_board_choice(usage, project_id, plan_id, s.id)),
        None => (None, None),
    };
    resolve_session(cfg, home, project, agent, step, board, None).choice
}

#[cfg(test)]
#[path = "session_skills_flow_tests.rs"]
mod flow_tests;
#[cfg(test)]
#[path = "session_skills_tests.rs"]
mod tests;
