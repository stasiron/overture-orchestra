use std::path::{Path, PathBuf};

use super::*;
use crate::command::{build_with, Vars};
use crate::config::defaults::default_config;
use crate::config::validate::validate;

const MODEL: &str = "qwen3-coder:30b";

fn local() -> LocalModelConfig {
    LocalModelConfig {
        code_model: MODEL.into(),
        ..Default::default()
    }
}

fn args(vars: &Vars) -> Vec<String> {
    let exe = |_: &str| Some(PathBuf::from(r"C:\Ollama\ollama.exe"));
    let p = local_coder(&local()).unwrap();
    build_with(&p, vars, Path::new("."), &exe).unwrap().args
}

fn downloaded(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_code_model_no_profile() {
    assert!(local_coder(&LocalModelConfig::default()).is_none());
    let blank = LocalModelConfig {
        code_model: "  ".into(),
        ..Default::default()
    };
    assert!(local_coder(&blank).is_none());
}

#[test]
fn prompt_goes_to_claude_after_double_dash() {
    let v = Vars {
        prompt: Some("fix the bug".into()),
        ..Default::default()
    };
    assert_eq!(
        args(&v),
        ["launch", "claude", "--model", MODEL, "--", "fix the bug"]
    );
}

#[test]
fn without_prompt_double_dash_stays_for_later_claude_flags() {
    let v = Vars {
        file: Some("orch.md".into()),
        ..Default::default()
    };
    assert_eq!(
        args(&v),
        [
            "launch",
            "claude",
            "--model",
            MODEL,
            "--",
            "--append-system-prompt-file",
            "orch.md"
        ]
    );
}

#[test]
fn profile_is_a_valid_claude_agent() {
    let p = local_coder(&local()).unwrap();
    assert_eq!(p.id, LOCAL_CODER_ID);
    assert_eq!(p.provider, Provider::Claude);
    assert_eq!(p.command, "ollama");
    let mut cfg = default_config();
    cfg.agents.push(p);
    assert!(validate(&cfg).is_empty(), "{:?}", validate(&cfg));
}

#[test]
fn downloaded_names_match_with_latest_tag() {
    let list = downloaded(&["qwen3-coder:30b", "llama3.2:latest", "me/tool:1b"]);
    assert!(is_downloaded("qwen3-coder:30b", &list));
    assert!(is_downloaded("llama3.2", &list));
    assert!(is_downloaded("me/tool:1b", &list));
    assert!(!is_downloaded("qwen3-coder", &list));
    assert!(!is_downloaded("qwen3-coder:480b", &list));
}

#[test]
fn sync_adds_only_when_model_is_downloaded() {
    let mut cfg = default_config();
    cfg.local_model = local();
    let before = cfg.agents.len();
    assert!(!sync_local_coder(&mut cfg, &downloaded(&["llama3.2:3b"])));
    assert_eq!(cfg.agents.len(), before);
    assert!(sync_local_coder(&mut cfg, &downloaded(&[MODEL])));
    assert_eq!(cfg.agents.len(), before + 1);
    assert!(!sync_local_coder(&mut cfg, &downloaded(&[MODEL])));
}

#[test]
fn sync_follows_model_change_and_removal() {
    let mut cfg = default_config();
    cfg.local_model = local();
    sync_local_coder(&mut cfg, &downloaded(&[MODEL, "devstral:24b"]));
    cfg.local_model.code_model = "devstral:24b".into();
    assert!(sync_local_coder(
        &mut cfg,
        &downloaded(&[MODEL, "devstral:24b"])
    ));
    let p = cfg.agents.iter().find(|a| a.id == LOCAL_CODER_ID).unwrap();
    assert_eq!(p.model.as_deref(), Some("devstral:24b"));
    assert!(sync_local_coder(&mut cfg, &downloaded(&[MODEL])));
    assert!(cfg.agents.iter().all(|a| a.id != LOCAL_CODER_ID));
}

#[test]
fn sync_keeps_profile_that_is_the_orchestrator() {
    let mut cfg = default_config();
    cfg.local_model = local();
    sync_local_coder(&mut cfg, &downloaded(&[MODEL]));
    cfg.orchestrator.agent_id = LOCAL_CODER_ID.into();
    cfg.orchestrator.effort = None;
    assert!(!sync_local_coder(&mut cfg, &[]));
    assert!(validate(&cfg).is_empty());
}
