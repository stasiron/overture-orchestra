use super::*;

fn after(text: &str) -> AttentionDetector {
    let mut d = AttentionDetector::new();
    d.on_output(text, 1_000);
    d
}

const CLAUDE_PERMISSION: &str = "\x1b[1mBash command\x1b[0m\r\n  npm test\r\n\r\n\
    Do you want to proceed?\r\n\x1b[36m❯ 1. Yes\x1b[0m\r\n  2. Yes, and don't ask again\r\n  3. No\r\n";

#[test]
fn claude_permission_prompt_is_waiting_after_short_silence() {
    let d = after(CLAUDE_PERMISSION);
    assert!(d.is_waiting(1_000 + 2_500));
}

#[test]
fn yes_no_question_is_waiting() {
    let d = after("Overwrite existing file? (y/N) ");
    assert!(d.is_waiting(5_000));
}

#[test]
fn active_output_is_not_waiting() {
    let d = after(CLAUDE_PERMISSION);
    assert!(!d.is_waiting(1_000 + 500));
}

#[test]
fn nothing_printed_is_not_waiting() {
    assert!(!AttentionDetector::new().is_waiting(60_000));
}

#[test]
fn plain_output_is_not_waiting_after_short_silence() {
    let d = after("Compiling overture-orchestra v0.1.0\r\n   Finished in 3.2s\r\n");
    assert!(!d.is_waiting(10_000));
}

#[test]
fn trailing_question_waits_only_after_long_silence() {
    let d = after("Which file should I start with?\r\n");
    assert!(!d.is_waiting(1_000 + 5_000));
    assert!(d.is_waiting(1_000 + 20_000));
}

#[test]
fn shell_prompt_after_long_silence_is_waiting() {
    let d = after("PS C:\\Projekty\\osada> ");
    assert!(d.is_waiting(1_000 + 20_000));
}

#[test]
fn ansi_sequences_in_tail_are_ignored() {
    let d = after("\x1b[2K\x1b[1G\x1b[33mContinue?\x1b[0m\x1b[?25h");
    assert_eq!(d.tail(), "Continue?");
    assert!(d.is_waiting(4_000));
}

#[test]
fn old_prompt_scrolled_out_of_window_is_not_waiting() {
    let mut d = AttentionDetector::new();
    d.on_output("Do you want to proceed?\r\n", 0);
    d.on_output(&"working...\r\n".repeat(100), 1_000);
    assert!(!d.is_waiting(5_000));
}

#[test]
fn tail_is_bounded() {
    let mut d = AttentionDetector::new();
    for i in 0..5_000 {
        d.on_output("zażółć ", i);
    }
    assert!(d.tail().chars().count() <= 4_000);
}

#[test]
fn claude_trust_dialog_is_waiting() {
    let d = after("Quick safety check\r\n❯ No, exit\r\n  Yes, I trust this folder\r\n\r\nEnter to confirm · Esc to cancel\r\n");
    assert!(d.is_waiting(1_000 + 2_500));
}

#[test]
fn agy_trust_dialog_is_waiting() {
    let d = after("Do you trust the contents of this project?\r\n> Yes, I trust this folder\r\n  No, exit\r\n\r\n  ↑/↓ Navigate · enter Confirm\r\n");
    assert!(d.is_waiting(1_000 + 2_500));
}
