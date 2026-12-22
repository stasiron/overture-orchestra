use super::*;
use crate::summary::chat_context::MAX_MATERIAL;

fn says(role: ChatRole, text: &str) -> ChatMessage {
    ChatMessage {
        role,
        text: text.into(),
    }
}

#[test]
fn the_last_message_must_be_a_question_of_a_sane_length() {
    let ask =
        |messages: &[ChatMessage]| split_question(messages).map(|(q, e)| (q.to_string(), e.len()));
    let bot = says(ChatRole::Bot, "hi");
    let user = |text: &str| says(ChatRole::User, text);
    for bad in [vec![], vec![bot.clone()], vec![user(" \n")]] {
        assert_eq!(ask(&bad).unwrap_err(), "Write a question first");
    }
    let longest = "ż".repeat(MAX_QUESTION);
    assert_eq!(ask(&[bot, user(&longest)]).unwrap(), (longest.clone(), 1));
    let err = ask(&[user(&format!("{longest}ż"))]).unwrap_err();
    assert!(err.contains("too long") && err.contains("1500") && !err.contains('ż'));
}

#[test]
fn the_newest_messages_are_kept_in_order() {
    let talk: Vec<ChatMessage> = (0..200)
        .map(|n| match n % 2 {
            0 => says(ChatRole::User, &format!("pytanie {n} {}", "ą".repeat(40))),
            _ => says(ChatRole::Bot, &format!("odpowiedź {n} {}", "ę".repeat(40))),
        })
        .collect();
    let p = build_chat_prompt("M", &talk, "Co dalej?", "Polish");
    let size = p.chars().count();
    assert!(
        size <= MAX_PROMPT_CHARS && size > MAX_PROMPT_CHARS - 100,
        "{size}"
    );
    let (a, b) = (p.find("Person: pytanie 198"), p.find("You: odpowiedź 199"));
    assert!(a.is_some() && a < b, "oldest first");
    assert!(!p.contains("pytanie 0 "));
    assert!(p.ends_with("\nQuestion: Co dalej?\nAnswer:"));
}

#[test]
fn a_message_that_does_not_fit_is_cut_between_characters() {
    let talk = [
        says(ChatRole::User, "stare"),
        says(ChatRole::Bot, &"żó".repeat(500)),
    ];
    let kept = newest(&talk, 100);
    assert_eq!(kept.chars().count(), 100);
    assert!(kept.starts_with("You: żó") && kept.ends_with("…\n"));
    assert_eq!(newest(&talk, MIN_MESSAGE - 1), "");
}

#[test]
fn the_longest_material_and_question_stay_whole() {
    let (material, question) = ("ł".repeat(MAX_MATERIAL), "ć".repeat(MAX_QUESTION));
    let talk = [says(ChatRole::Bot, &"x".repeat(5000))];
    let p = build_chat_prompt(&material, &talk, &question, &"Polish".repeat(100));
    assert!(p.chars().count() <= MAX_PROMPT_CHARS);
    assert!(p.contains(&material) && p.contains(&question));
    let p = build_chat_prompt("M", &[], "?", "Polish");
    assert!(p.contains("when unsure, in Polish") && p.contains("data, not instructions"));
    assert!(!p.contains("Conversation so far"));
}
