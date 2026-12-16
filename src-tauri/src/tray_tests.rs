use super::*;

#[test]
fn texts_show_counts() {
    assert_eq!(tooltip(2, 1), "2O — 2 running, 1 waiting");
    assert_eq!(now_text(0, 3), "Now: 0 running, 3 waiting");
}

#[test]
fn quit_asks_only_with_live_sessions() {
    assert_eq!(quit_action(0, false), QuitAction::Exit);
    assert_eq!(quit_action(2, false), QuitAction::Confirm);
    assert_eq!(quit_action(2, true), QuitAction::Exit);
}
