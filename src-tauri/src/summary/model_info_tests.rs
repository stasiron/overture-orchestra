use super::*;

/// Shortened output of `ollama show -v` (ollama 0.40.25, 2026-12-24).
const QWEN25_CODER: &str = "  Model
    architecture        qwen2
    parameters          14.8B
    context length      32768
    embedding length    5120

  Capabilities
    completion
    tools
    insert

  Metadata
    general.architecture                      qwen2
    qwen2.attention.head_count                40
    qwen2.attention.head_count_kv             8
    qwen2.block_count                         48
    qwen2.context_length                      32768
    qwen2.embedding_length                    5120
    qwen2.rope.freq_base                      1e+06

  Tensors
    token_embd.weight            Q4_K    [5120 152064]
";

const QWEN3: &str = "  Model
    architecture        qwen3
    parameters          14.8B
    context length      40960

  Capabilities
    completion
    tools
    thinking
        levels     false, true
        default    true

  Metadata
    qwen3.attention.head_count                40
    qwen3.attention.head_count_kv             8
    qwen3.attention.key_length                128
    qwen3.block_count                         40
    qwen3.embedding_length                    5120
";

#[test]
fn key_length_comes_from_the_embedding_when_missing() {
    assert_eq!(
        parse_show(QWEN25_CODER),
        Some(ModelInfo {
            params_b: Some(14.8),
            context_max: Some(32768),
            tools: true,
            kv_bytes_per_token: Some(196_608),
        })
    );
}

#[test]
fn key_length_from_the_metadata_wins() {
    // 2 * 40 * 8 * 256 * 2, not the 128 of embedding / heads.
    let longer = QWEN3.replace("key_length                128", "key_length    256");
    assert_eq!(
        parse_show(&longer).unwrap().kv_bytes_per_token,
        Some(327_680)
    );
    let info = parse_show(QWEN3).unwrap();
    assert_eq!(info.kv_bytes_per_token, Some(163_840));
    assert!(info.tools);
}

#[test]
fn missing_data_stays_unknown() {
    let list = QWEN3.replace(
        "head_count_kv             8",
        "head_count_kv    [8 8 8 ...+37 more]",
    );
    assert_eq!(parse_show(&list).unwrap().kv_bytes_per_token, None);
    let bare = parse_show("  Model\n    architecture    x\n    parameters    567.75M\n").unwrap();
    assert_eq!(bare.params_b, Some(0.56775));
    assert_eq!((bare.context_max, bare.kv_bytes_per_token), (None, None));
    assert_eq!(parse_show(""), None);
    assert_eq!(parse_show("Error: model 'x' not found"), None);
}

#[test]
fn tools_count_only_as_a_capability() {
    let text =
        "  Model\n    architecture    x\n\n  Capabilities\n    completion\n\n  System\n    tools\n";
    assert!(!parse_show(text).unwrap().tools);
}

#[test]
fn a_model_is_read_once_per_id() {
    let cache = Cache::default();
    let info = || parse_show(QWEN3);
    assert_eq!(cached(&cache, "m", "1", || None), None);
    assert_eq!(cached(&cache, "m", "1", info), info());
    assert_eq!(cached(&cache, "m", "1", || panic!("asked twice")), info());
    assert_eq!(cached(&cache, "m", "2", || None), None);
}
