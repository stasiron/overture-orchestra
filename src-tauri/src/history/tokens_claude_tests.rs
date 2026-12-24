use super::*;

#[test]
fn claude_conversations_count_with_their_cost_and_no_tokens() {
    let claude = |session: &str, usd: f64| {
        let mut r = rec(
            session,
            Some("c1"),
            Some((900, 40)),
            Some("claude-opus-5-5"),
        );
        r.agent_id = Some("claude-opus".into());
        r.cost_usd = Some(usd);
        r
    };
    // The agent is gone from the config: the model's name still tells Claude Code.
    let records = [claude("s1", 1.0), claude("s2", 3.0), claude("s2", 0.5)];
    let got = &stats_of(&records)[0];
    assert_eq!(
        (got.input, got.output, got.cost_usd, got.conversations),
        (None, None, Some(3.5), 1)
    );
    // A Claude model run by another program keeps that program's totals.
    let agy = AgentProfile {
        id: "claude-opus".into(),
        provider: Provider::Antigravity,
        ..Default::default()
    };
    assert_eq!(token_stats(&records, &[agy])[0].input, Some(900));
}
