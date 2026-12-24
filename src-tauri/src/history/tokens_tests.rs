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
        agent_id: Some("gemini-neon".into()),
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
        cost_usd: None,
        skills: Default::default(),
    }
}

const PRO: Option<&str> = Some("gemini-pro");

fn stats_of(records: &[HistoryRecord]) -> Vec<TokenStats> {
    token_stats(records, &[])
}

#[test]
fn a_conversation_counts_with_its_maximum_even_across_sessions() {
    let stats = stats_of(&[
        rec("s1", Some("c1"), Some((100, 10)), PRO),
        rec("s1", Some("c1"), Some((300, 30)), PRO),
        // Continued in a new 2O session: the totals go on.
        rec("s2", Some("c1"), Some((500, 45)), PRO),
    ]);
    assert_eq!(stats.len(), 1);
    assert_eq!(
        (stats[0].input, stats[0].output, stats[0].conversations),
        (Some(500), Some(45), 1)
    );
    assert_eq!(stats[0].model.as_deref(), PRO);
    assert_eq!(stats[0].agent_id, None);
}

#[test]
fn conversations_are_summed_per_project_and_model() {
    let mut other = rec("s4", None, Some((7, 1)), PRO);
    other.project_id = "q".into();
    let stats = stats_of(&[
        rec("s1", Some("c1"), Some((100, 10)), PRO),
        rec("s2", Some("c2"), Some((50, 5)), PRO),
        rec("s3", None, Some((20, 2)), Some("gemini-flash")),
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
            ("p", Some("gemini-flash"), Some(20), Some(2), 1),
            ("p", PRO, Some(150), Some(15), 2),
            ("q", PRO, Some(7), Some(1), 1)
        ]
    );
}

#[test]
fn records_without_tokens_are_skipped_and_without_a_model_keep_the_agent() {
    let mut agy = rec("g1", None, Some((40, 4)), None);
    agy.agent_id = Some("gemini-neon".into());
    let stats = stats_of(&[rec("s1", Some("c1"), None, PRO), agy.clone(), agy]);
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].model, None);
    assert_eq!(stats[0].agent_id.as_deref(), Some("gemini-neon"));
    assert_eq!((stats[0].input, stats[0].conversations), (Some(40), 1));
    assert!(stats_of(&[]).is_empty());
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
    assert!(stats_of(&[r]).is_empty());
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
    let stats = stats_of(&[a, b, none]);
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].model.as_deref(), Some("llama3.2:3b"));
    assert_eq!(
        (stats[0].input, stats[0].output, stats[0].conversations),
        (Some(500), Some(60), 2)
    );
}

#[path = "tokens_claude_tests.rs"]
mod claude;
