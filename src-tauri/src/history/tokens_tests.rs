use super::*;
use crate::history::HistoryEvent;
use crate::pty::SessionKind;

fn rec(
    session: &str,
    conv: Option<&str>,
    tokens: Option<(u64, u64)>,
    model: Option<&str>,
) -> HistoryRecord {
    HistoryRecord {
        ts_ms: 1,
        session_id: session.into(),
        project_id: "p".into(),
        agent_id: Some("claude-opus".into()),
        kind: SessionKind::Task,
        plan_id: None,
        step: None,
        title: "t".into(),
        event: HistoryEvent::Waiting,
        exit_code: None,
        conversation_id: conv.map(String::from),
        cwd: None,
        input_tokens: tokens.map(|t| t.0),
        output_tokens: tokens.map(|t| t.1),
        model: model.map(String::from),
    }
}

const OPUS: Option<&str> = Some("claude-opus-5-5");

#[test]
fn a_conversation_counts_with_its_maximum_even_across_sessions() {
    let stats = token_stats(&[
        rec("s1", Some("c1"), Some((100, 10)), OPUS),
        rec("s1", Some("c1"), Some((300, 30)), OPUS),
        // Continued in a new 2O session: the totals go on.
        rec("s2", Some("c1"), Some((500, 45)), OPUS),
    ]);
    assert_eq!(stats.len(), 1);
    assert_eq!(
        (stats[0].input, stats[0].output, stats[0].conversations),
        (500, 45, 1)
    );
    assert_eq!(stats[0].model.as_deref(), OPUS);
    assert_eq!(stats[0].agent_id, None);
}

#[test]
fn conversations_are_summed_per_project_and_model() {
    let mut other = rec("s4", None, Some((7, 1)), OPUS);
    other.project_id = "q".into();
    let stats = token_stats(&[
        rec("s1", Some("c1"), Some((100, 10)), OPUS),
        rec("s2", Some("c2"), Some((50, 5)), OPUS),
        rec("s3", None, Some((20, 2)), Some("claude-sonnet-5-5")),
        other,
    ]);
    let got: Vec<_> = stats
        .iter()
        .map(|s| {
            (
                s.project_id.as_str(),
                s.model.as_deref(),
                s.input,
                s.output,
                s.conversations,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("p", OPUS, 150, 15, 2),
            ("p", Some("claude-sonnet-5-5"), 20, 2, 1),
            ("q", OPUS, 7, 1, 1)
        ]
    );
}

#[test]
fn records_without_tokens_are_skipped_and_without_a_model_keep_the_agent() {
    let mut agy = rec("g1", None, Some((40, 4)), None);
    agy.agent_id = Some("gemini-neon".into());
    let stats = token_stats(&[rec("s1", Some("c1"), None, OPUS), agy.clone(), agy]);
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].model, None);
    assert_eq!(stats[0].agent_id.as_deref(), Some("gemini-neon"));
    assert_eq!((stats[0].input, stats[0].conversations), (40, 1));
    assert!(token_stats(&[]).is_empty());
}

#[test]
fn old_records_without_the_new_fields_still_load() {
    let line = r#"{"tsMs":5,"sessionId":"s","projectId":"p","agentId":null,"kind":"manual",
        "planId":null,"step":null,"title":"t","event":"exited","exitCode":0}"#;
    let r: HistoryRecord = serde_json::from_str(line).unwrap();
    assert_eq!(
        (r.input_tokens, r.output_tokens, r.model.clone()),
        (None, None, None)
    );
    assert!(token_stats(&[r]).is_empty());
}

#[test]
fn the_range_starts_days_before_now() {
    assert_eq!(from_ms(1, 100_000_000), 100_000_000 - 86_400_000);
    assert_eq!(from_ms(30, 5), 0);
}

#[test]
fn summaries_count_per_local_model() {
    let mut a = HistoryRecord::summary("p", "2o/x/step-1", "llama3.2:3b", 1);
    a.input_tokens = Some(400);
    a.output_tokens = Some(50);
    let mut b = HistoryRecord::summary("p", "2o/x/step-2", "llama3.2:3b", 2);
    b.input_tokens = Some(100);
    b.output_tokens = Some(10);
    let none = HistoryRecord::summary("p", "2o/x/step-3", "llama3.2:3b", 3);
    let stats = token_stats(&[a, b, none]);
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].model.as_deref(), Some("llama3.2:3b"));
    assert_eq!(
        (stats[0].input, stats[0].output, stats[0].conversations),
        (500, 60, 2)
    );
}
