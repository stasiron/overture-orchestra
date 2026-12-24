use super::*;
use crate::config::SkillChoice;
use crate::history::cost_plans::RowKind;
use crate::history::HistoryEvent;
use crate::pty::SessionKind;

fn rec(session: &str, step: Option<u32>, usd: Option<f64>) -> HistoryRecord {
    HistoryRecord {
        ts_ms: 1,
        session_id: session.into(),
        project_id: "p".into(),
        agent_id: Some("claude-opus".into()),
        kind: match step {
            Some(_) => SessionKind::Task,
            None => SessionKind::Manual,
        },
        plan_id: step.map(|_| "demo".into()),
        step,
        title: "t".into(),
        event: HistoryEvent::Waiting,
        exit_code: None,
        conversation_id: None,
        cwd: None,
        input_tokens: None,
        output_tokens: None,
        model: None,
        cost_usd: usd,
        skills: SkillChoice::default(),
    }
}

fn of_conversation(id: &str, r: HistoryRecord) -> HistoryRecord {
    HistoryRecord {
        conversation_id: Some(id.into()),
        ..r
    }
}

fn totals(records: &[HistoryRecord]) -> Vec<Option<f64>> {
    conversations(records).iter().map(|c| c.usd).collect()
}

#[test]
fn a_drop_after_clear_adds_the_previous_peak() {
    let runs = [1.0, 2.5, 0.0, 0.5, 4.0, 3.0].map(|usd| rec("s1", None, Some(usd)));
    assert_eq!(totals(&runs), [Some(2.5 + 4.0 + 3.0)]);
}

#[test]
fn a_resumed_conversation_with_a_growing_cost_counts_once() {
    // The new 2O session learns the conversation id only after its first record.
    let records = [
        of_conversation("c1", rec("s1", None, Some(2.0))),
        rec("s2", None, None),
        of_conversation("c1", rec("s2", None, Some(3.0))),
    ];
    assert_eq!(totals(&records), [Some(3.0)]);
}

#[test]
fn plans_add_steps_and_orchestrator_and_keep_the_rest_apart() {
    let orchestrator = |session: &str, plan: Option<&str>, usd| HistoryRecord {
        kind: SessionKind::Orchestrator,
        plan_id: plan.map(String::from),
        ..rec(session, None, usd)
    };
    let shell = HistoryRecord {
        agent_id: None,
        ..rec("sh", None, None)
    };
    let report = cost_report(
        &[
            rec("s1", Some(1), Some(1.0)),
            rec("s2", Some(2), None),
            orchestrator("o1", Some("demo"), Some(0.5)),
            orchestrator("o2", None, Some(0.25)),
            rec("t1", None, None),
            shell,
        ],
        &Bugs::new(),
    );
    let got: Vec<_> = report
        .plans
        .iter()
        .map(|p| {
            (
                p.kind,
                p.steps_usd,
                p.orchestrator_usd,
                p.total_usd,
                p.steps,
                p.uncosted,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (RowKind::Plan, Some(1.0), Some(0.5), Some(1.5), 2, 1),
            (RowKind::NoPlan, None, Some(0.25), Some(0.25), 0, 0),
            // Unknown, not 0.
            (RowKind::Terminals, None, None, None, 0, 1),
        ]
    );
}

#[test]
fn skill_rows_count_steps_with_median_reopenings_and_bugs() {
    let ultra = |mut r: HistoryRecord| {
        r.skills
            .modes
            .insert("ponytail@ponytail".into(), "ultra".into());
        r
    };
    let bugs = Bugs::from([(("p".into(), "demo".into(), 1), 2)]);
    let report = cost_report(
        &[
            ultra(rec("s1", Some(1), Some(1.0))),
            // Reopened: the step keeps its first level and gets the whole cost.
            rec("s1b", Some(1), Some(1.0)),
            ultra(rec("s2", Some(2), Some(5.0))),
            ultra(rec("s3", Some(3), None)),
            rec("s4", Some(4), None),
        ],
        &bugs,
    );
    let got: Vec<_> = report
        .skills
        .iter()
        .map(|s| (s.level.as_str(), s.steps, s.median_usd, s.reopened, s.bugs))
        .collect();
    assert_eq!(
        got,
        [("none", 1, None, 0, 0), ("ultra", 3, Some(3.5), 1, 2)]
    );
}
