//! Which agents `sync_local_coder` leaves alone, and how ids stay with their models.

use super::*;

#[test]
fn equal_ids_get_a_number_that_stays_with_the_model() {
    let mut cfg = default_config();
    let mut by_hand = local_coder("local-x-7b".into(), "ollama", &ready("x:7b"));
    by_hand.args = strings(&["run", "x:7b", "{prompt}"]);
    cfg.agents.push(by_hand.clone());
    sync(&mut cfg, &[ready("x.y:1b"), ready("x-y:1b"), ready("x:7b")]);
    assert_eq!(
        own(&cfg),
        ["local-x-y-1b", "local-x-y-1b-2", "local-x-7b-2"]
    );
    assert!(!sync(
        &mut cfg,
        &[ready("x-y:1b"), ready("x:7b"), ready("x.y:1b")]
    ));
    sync(&mut cfg, &[]);
    assert_eq!(agent(&mut cfg, "local-x-7b"), &by_hand);
}

#[test]
fn no_answer_from_ollama_changes_nothing() {
    let mut cfg = with_old_agent();
    sync(&mut cfg, &[ready("c:7b")]);
    let before = cfg.clone();
    assert!(!sync_local_coder(&mut cfg, None));
    let silent = InstalledModel {
        role: ModelRole::Summary,
        variant_ready: false,
        described: false,
        ..ready("c:7b")
    };
    assert!(!sync(&mut cfg, &[silent]));
    assert_eq!(cfg, before);
}

#[test]
fn old_agent_gives_way_unless_it_is_needed() {
    let mut cfg = with_old_agent();
    agent(&mut cfg, OLD_ID).enabled = false;
    assert!(sync(&mut cfg, &[ready(MODEL)]));
    assert_eq!(own(&cfg), [ID]);
    assert!(!agent(&mut cfg, ID).enabled);

    let mut orchestrator = with_old_agent();
    orchestrator.orchestrator.agent_id = OLD_ID.into();
    orchestrator.orchestrator.effort = None;
    assert!(!sync(&mut orchestrator, &[]));

    let mut only = with_old_agent();
    only.agents
        .iter_mut()
        .for_each(|a| a.enabled = a.id == OLD_ID);
    assert!(!sync(&mut only, &[]));
    assert_eq!(own(&only), [OLD_ID]);
}
