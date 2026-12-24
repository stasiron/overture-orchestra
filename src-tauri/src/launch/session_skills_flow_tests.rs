use std::fs;
use std::path::Path;

use serde_json::Value;

use super::tests::{cfg_with_project, fake_home, write};
use super::*;
use crate::command::ConversationMode;
use crate::config::SkillRule;
use crate::launch::{plan_pop_out, plan_start, StartRequest};
use crate::plan::PlanStep;
use crate::restore::start::plan_restore;
use crate::restore::OpenSession;
use crate::usage::cli::settings_json;

fn usage_in(data: &Path) -> UsagePaths {
    let settings = data.join("claude-settings.json");
    let json = settings_json(
        Path::new("C:/2o.exe"),
        &data.join("status"),
        &data.join("sig"),
    );
    write(&settings, &json);
    UsagePaths {
        settings: Some(settings),
        agy_settings: None,
        dir: data.join("status"),
    }
}

fn settings_json_from_args(args: &[String]) -> Value {
    let i = args.iter().position(|a| a == "--settings").unwrap();
    serde_json::from_str(&fs::read_to_string(&args[i + 1]).unwrap()).unwrap()
}

#[test]
fn map_session_keeps_understand_enabled_across_restore_and_pop_out() {
    let home = fake_home(false);
    let data = tempfile::tempdir().unwrap();
    let proj = tempfile::tempdir().unwrap();
    let cfg = cfg_with_project(proj.path());
    let usage = usage_in(data.path());
    let claude = cfg.agents.iter().find(|a| a.id == "claude-sonnet").unwrap();
    let req = StartRequest {
        project_id: "p1".into(),
        agent_id: Some("claude-sonnet".into()),
        prompt: Some("/understand".into()),
        conversation: ConversationMode::New,
        external: false,
        cols: 80,
        rows: 24,
        effort: None,
    };
    let (_, mut meta) = plan_start(&cfg, &req, Some("conv-1")).unwrap();
    let p = &cfg.projects[0];
    let r = resolve_session(
        &cfg,
        Some(home.path()),
        p,
        claude,
        None,
        None,
        Some("/understand"),
    );
    meta.skills = r.choice;
    assert_eq!(meta.skills.states["understand-anything@ua"], SkillState::On);

    let saved = OpenSession::from_info(&meta, 100);
    let (r_spec, r_meta) = plan_restore(&cfg, &usage, &saved).unwrap();
    assert_eq!(r_meta.skills, meta.skills);
    let rj = settings_json_from_args(&r_spec.args);
    assert!(rj["enabledPlugins"]["understand-anything@ua"] == true && rj.get("hooks").is_some());
    assert!(rj.get("statusLine").is_some());

    let (ext_spec, _) = plan_pop_out(&cfg, &meta, &usage).unwrap();
    let ej = settings_json_from_args(&ext_spec.args);
    assert!(ej["enabledPlugins"]["understand-anything@ua"] == true && ej.get("hooks").is_none());
    assert!(ej.get("statusLine").is_none());
}

#[test]
fn antigravity_mode_sentence_and_filtered_step_skills() {
    let proj = tempfile::tempdir().unwrap();
    let mut cfg = cfg_with_project(proj.path());
    cfg.skill_rules = vec![SkillRule {
        choice: serde_json::from_str(r#"{"modes":{"ponytail@ponytail":"ultra"}}"#).unwrap(),
        ..Default::default()
    }];
    let step: PlanStep = serde_json::from_str(
        r#"{"id":1,"title":"t","task":"t","agentId":"gemini-neon","effort":null,"dependsOn":[],"files":[],"verify":null,"skills":["teach","ponytail"],"modes":{},"done":false,"doneInBranch":false}"#,
    )
    .unwrap();
    let board: SkillChoice = serde_json::from_str(r#"{"states":{"teach":"off"}}"#).unwrap();
    let agy = cfg.agents.iter().find(|a| a.id == "gemini-neon").unwrap();
    let claude = cfg.agents.iter().find(|a| a.id == "claude-sonnet").unwrap();
    let (with_pt, without_pt, p) = (fake_home(true), fake_home(false), &cfg.projects[0]);

    let r = resolve_session(
        &cfg,
        Some(with_pt.path()),
        p,
        agy,
        Some(&step),
        Some(board.clone()),
        None,
    );
    assert_eq!(
        r.mode_sentences,
        ["Przez całe zadanie stosuj skill `ponytail`, poziom ultra."]
    );
    assert_eq!(r.prompt_skills, ["ponytail"]);

    let cr = resolve_session(
        &cfg,
        Some(with_pt.path()),
        p,
        claude,
        Some(&step),
        Some(board),
        None,
    );
    assert!(cr.mode_sentences.is_empty() && cr.prompt_skills == ["ponytail"]);

    cfg.skill_rules[0]
        .choice
        .modes
        .insert("ponytail@ponytail".into(), "off".into());
    assert!(
        resolve_session(&cfg, Some(with_pt.path()), p, agy, Some(&step), None, None)
            .mode_sentences
            .is_empty()
    );

    cfg.skill_rules[0]
        .choice
        .modes
        .insert("ponytail@ponytail".into(), "ultra".into());
    assert!(resolve_session(
        &cfg,
        Some(without_pt.path()),
        p,
        agy,
        Some(&step),
        None,
        None
    )
    .mode_sentences
    .is_empty());
}
