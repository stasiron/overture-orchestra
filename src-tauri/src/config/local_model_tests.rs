use super::*;
use crate::config::defaults::default_config;
use crate::config::AppConfig;

#[test]
fn defaults_are_off() {
    let c = LocalModelConfig::default();
    assert!(!c.enabled);
    assert_eq!(c.command, "ollama");
    assert_eq!(c.language, "Polish");
    assert!(c.warnings().is_empty());
}

#[test]
fn missing_fields_use_defaults() {
    let c: LocalModelConfig = serde_json::from_str(r#"{"summaryModel":"m:1b"}"#).unwrap();
    assert_eq!(c.summary_model, "m:1b");
    assert_eq!(c.command, "ollama");
    assert!(!c.enabled);
}

#[test]
fn serializes_camel_case() {
    let v = serde_json::to_value(LocalModelConfig::default()).unwrap();
    assert!(v.get("summaryModel").is_some() && v.get("roles").is_some());
    assert!(v.get("codeModel").is_none());
}

#[test]
fn enabled_without_model_warns() {
    let c = LocalModelConfig {
        enabled: true,
        ..Default::default()
    };
    assert_eq!(c.warnings().len(), 1);
    let ok = LocalModelConfig {
        summary_model: "m:1b".into(),
        ..c
    };
    assert!(ok.warnings().is_empty());
    let cloud = LocalModelConfig {
        summary_model: "gemma4:cloud".into(),
        ..ok
    };
    assert!(cloud.warnings()[0].contains("gemma4:cloud runs in the cloud"));
}

#[test]
fn cloud_model_names() {
    for cloud in [
        "gemma4:cloud",
        "gpt-oss:20b-cloud",
        " me/x:Cloud ",
        "x:7B-CLOUD",
    ] {
        assert!(is_cloud_model(cloud), "{cloud}");
    }
    for local in [
        "",
        "gemma3:4b",
        "cloud",
        "my-cloud",
        "cloud:7b",
        "host:5000/x-cloud",
    ] {
        assert!(!is_cloud_model(local), "{local}");
    }
}

/// The local model settings of a whole config file that stores `local`.
fn loaded(local: serde_json::Value) -> LocalModelConfig {
    let mut v = serde_json::to_value(default_config()).unwrap();
    v["localModel"] = local;
    serde_json::from_value::<AppConfig>(v).unwrap().local_model
}

#[test]
fn old_code_model_becomes_a_coding_role() {
    let old = loaded(serde_json::json!({"enabled": true, "codeModel": "qwen3:14b"}));
    assert!(old.enabled);
    assert_eq!(old.command, "ollama");
    assert_eq!(old.roles["qwen3:14b"], ModelRole::Coding);
    let again = loaded(serde_json::to_value(&old).unwrap());
    assert_eq!(again, old);

    let empty = loaded(serde_json::json!({"codeModel": " "}));
    assert_eq!(empty, LocalModelConfig::default());
    let chosen = serde_json::json!({"codeModel": "x", "roles": {"x:latest": "summary"}});
    assert_eq!(loaded(chosen).roles["x:latest"], ModelRole::Summary);
}
