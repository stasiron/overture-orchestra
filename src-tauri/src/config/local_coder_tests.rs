use std::path::{Path, PathBuf};

use super::*;
use crate::command::{build_with, Vars};
use crate::config::defaults::default_config;
use crate::config::model_names::variant_name;
use crate::config::validate::{is_kebab_case, validate};

#[path = "local_coder_keep_tests.rs"]
mod keep;

const MODEL: &str = "qwen3-coder:30b";
const ID: &str = "local-qwen3-coder-30b";

fn ready(name: &str) -> InstalledModel {
    InstalledModel {
        name: name.into(),
        recommended_role: ModelRole::Coding,
        reason: String::new(),
        role: ModelRole::Coding,
        tools: true,
        context_max: Some(262_144),
        context: 32768,
        weights_mb: 1,
        kv_bytes_per_token: None,
        variant: variant_name(name, 32768),
        variant_ready: true,
        described: true,
    }
}

fn sync(cfg: &mut AppConfig, models: &[InstalledModel]) -> bool {
    let changed = sync_local_coder(cfg, Some(&models.to_vec()));
    assert!(validate(cfg).is_empty(), "{:?}", validate(cfg));
    changed
}

/// Ids of the agents 2O made.
fn own(cfg: &AppConfig) -> Vec<&str> {
    let own = cfg.agents.iter().filter(|a| is_own(a));
    own.map(|a| a.id.as_str()).collect()
}

fn agent<'a>(cfg: &'a mut AppConfig, id: &str) -> &'a mut AgentProfile {
    cfg.agents.iter_mut().find(|a| a.id == id).unwrap()
}

/// The defaults plus the agent of 2O up to 0.10.0.
fn with_old_agent() -> AppConfig {
    let mut cfg = default_config();
    let mut old = local_coder(OLD_ID.into(), "ollama", &ready(MODEL));
    old.model = Some(MODEL.into());
    cfg.agents.push(old);
    cfg
}

#[test]
fn flags_of_claude_go_after_the_double_dash() {
    let exe = |_: &str| Some(PathBuf::from(r"C:\Ollama\ollama.exe"));
    let p = local_coder(ID.into(), "ollama", &ready(MODEL));
    let args = |v: &Vars| build_with(&p, v, Path::new("."), &exe).unwrap().args;
    let start = [
        "launch",
        "claude",
        "--model",
        "qwen3-coder:30b-2o-32k",
        "--",
    ];
    let with_prompt = Vars {
        prompt: Some("fix the bug".into()),
        ..Default::default()
    };
    assert_eq!(args(&with_prompt), [&start[..], &["fix the bug"]].concat());
    let with_file = Vars {
        file: Some("orch.md".into()),
        ..Default::default()
    };
    let file = ["--append-system-prompt-file", "orch.md"];
    assert_eq!(args(&with_file), [&start[..], &file].concat());
}

#[test]
fn ids_are_kebab_case() {
    for (model, id) in [
        ("qwen2.5-coder:14b", "local-qwen2-5-coder-14b"),
        ("hf.co/Me/X--GGUF:Q4_K_M", "local-hf-co-me-x-gguf-q4-k-m"),
        ("żółw:7b", "local-w-7b"),
    ] {
        assert_eq!(id_for(model), id);
        assert!(is_kebab_case(id));
    }
}

#[test]
fn one_agent_for_each_prepared_coding_model() {
    let mut cfg = default_config();
    let summary = InstalledModel {
        role: ModelRole::Summary,
        ..ready("a:7b")
    };
    let not_ready = InstalledModel {
        variant_ready: false,
        ..ready("b:7b")
    };
    let models = [ready(MODEL), summary, not_ready, ready("c:7b")];
    assert!(sync(&mut cfg, &models));
    assert_eq!(own(&cfg), [ID, "local-c-7b"]);
    assert!(!sync(&mut cfg, &models));
    let a = agent(&mut cfg, ID);
    assert_eq!((a.label.as_str(), &a.provider), (MODEL, &Provider::Claude));
    assert!(sync(&mut cfg, &[]));
    assert!(own(&cfg).is_empty());
}

#[test]
fn another_context_keeps_the_id_and_the_switch() {
    let mut cfg = default_config();
    sync(&mut cfg, &[ready(MODEL)]);
    agent(&mut cfg, ID).enabled = false;
    let longer = InstalledModel {
        variant: variant_name(MODEL, 65536),
        ..ready(MODEL)
    };
    assert!(sync(&mut cfg, &[longer]));
    let a = agent(&mut cfg, ID);
    assert_eq!(a.model.as_deref(), Some("qwen3-coder:30b-2o-64k"));
    assert!(!a.enabled);
}
