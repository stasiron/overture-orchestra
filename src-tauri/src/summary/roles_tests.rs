use super::*;
use crate::summary::catalog::catalog;

const GB: u64 = 1024;

fn listed(name: &str, size_mb: u64) -> Listed {
    Listed {
        name: name.into(),
        id: "1".into(),
        size_mb: Some(size_mb),
    }
}

/// qwen2.5-coder:14b as Ollama describes it.
fn coder() -> ModelInfo {
    ModelInfo {
        params_b: Some(14.8),
        context_max: Some(32768),
        tools: true,
        kv_bytes_per_token: Some(196_608),
    }
}

fn model(name: &str, info: Option<ModelInfo>, vram: Option<u64>) -> InstalledModel {
    let config = LocalModelConfig::default();
    installed(&listed(name, 8584), info, vram, &catalog(), &config, &[])
}

#[test]
fn coding_needs_tools_context_size_and_memory() {
    let why = |name: &str, info: ModelInfo, vram| {
        let m = model(name, Some(info), vram);
        assert_eq!(m.role, m.recommended_role);
        (m.role == ModelRole::Coding, m.reason)
    };
    let big = Some(16303);
    assert!(why("qwen2.5-coder:14b", coder(), big).0);
    assert!(why("not-in-catalog:14b", coder(), big).0);
    // 8584 MiB of weights + 6 GiB for 32768 tokens = 14728 MiB.
    assert!(why("qwen2.5-coder:14b", coder(), Some(14728)).0);

    let small = ModelInfo {
        params_b: Some(3.2),
        ..coder()
    };
    assert!(why("qwen2.5-coder:14b", small.clone(), big).0);
    let short = ModelInfo {
        context_max: Some(8192),
        ..coder()
    };
    let unknown = ModelInfo {
        kv_bytes_per_token: None,
        ..coder()
    };
    let no_tools = ModelInfo {
        tools: false,
        ..coder()
    };
    for (name, info, vram, reason) in [
        ("x:14b", no_tools, big, "Cannot use tools"),
        ("x:14b", short, big, "longest context is 8K"),
        ("x:14b", unknown, big, "memory its context needs is unknown"),
        ("x:3b", small, big, "Too small for coding: 3.2B"),
        ("qwen2.5:7b", coder(), big, "as a summary model"),
        (
            "x:14b",
            coder(),
            Some(8 * GB),
            "Needs 14.4 GB with a 32K context",
        ),
        ("x:14b", coder(), Some(14727), "Needs 14.4 GB"),
        ("x:14b", coder(), None, "No graphics card"),
    ] {
        let (coding, text) = why(name, info, vram);
        assert!(!coding && text.contains(reason), "{name}: {text}");
    }
}

#[test]
fn default_context_is_the_longest_that_fits() {
    let long = ModelInfo {
        context_max: Some(262_144),
        ..coder()
    };
    let context = |info: &ModelInfo, vram| model("x:14b", Some(info.clone()), vram).context;
    assert_eq!(context(&coder(), Some(16303)), 32768);
    assert_eq!(context(&long, Some(16303)), 40960);
    assert_eq!(context(&long, Some(48 * GB)), 65536);
    assert_eq!(context(&long, Some(8 * GB)), 16384);
    assert_eq!(context(&long, None), 16384);
}

#[test]
fn choices_of_the_person_win_except_for_cloud_models() {
    let mut config = LocalModelConfig::default();
    for name in ["x:14b", "y:20b-cloud"] {
        config.roles.insert(name.into(), ModelRole::Coding);
        config.contexts.insert(name.into(), 24576);
    }
    let names = ["x:14b", "x:14b-2o-24k"].map(String::from);
    let get =
        |name: &str, info| installed(&listed(name, 1), info, None, &catalog(), &config, &names);
    let x = get("x:14b", Some(coder()));
    assert_eq!(x.recommended_role, ModelRole::Summary);
    assert_eq!(x.role, ModelRole::Coding);
    assert_eq!((x.context, x.variant.as_str()), (24576, "x:14b-2o-24k"));
    assert!(x.variant_ready && x.described);
    let cloud = get("y:20b-cloud", None);
    assert_eq!(cloud.role, ModelRole::Summary);
    assert!(cloud.reason.contains("cloud") && cloud.described);
    assert!(!get("x:14b", None).described);

    config.contexts.insert("x:14b".into(), 5);
    let x = installed(&listed("x:14b", 1), None, None, &[], &config, &names);
    assert_eq!(x.context, 16384);
    assert!(!x.variant_ready);
}

#[test]
fn serializes_for_the_ui() {
    let v = serde_json::to_value(model("x:14b", Some(coder()), None)).unwrap();
    assert_eq!(v["recommendedRole"], "summary");
    assert_eq!(v["kvBytesPerToken"], 196_608);
    assert_eq!(v["variantReady"], false);
    assert!(v.get("described").is_none());
}
