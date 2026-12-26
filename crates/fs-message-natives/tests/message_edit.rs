//! `message.edit` on a real host: only the author changes the body, everybody else gets the answer of an unknown id, and the edit is
//! shown by `editedAt`.

#![allow(clippy::result_large_err)]

mod common;

use common::{World, person, world};
use fs_kernel_types::BasicValue as _;
use fs_objects::ObjectId;
use fs_record_words::RecordUnit as _;

/// A talk of the owner with a friend and one message of the owner; the friend can ask words too.
fn talk(w: &World) -> (String, String, fs_kernel_types::PersonRef) {
    let friend_id = ObjectId::new();
    let friend = person(friend_id).id.canonical();
    let conversation = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &friend), ("title", "plans")],
        )
        .expect("the conversation is made")
        .record;
    let message = w
        .run(
            "message.send",
            "Message",
            &[("conversation", &conversation), ("body", "hello")],
        )
        .expect("the message goes out")
        .record;
    (conversation, message, person(friend_id))
}

/// The whole refusal as text, with the id the caller put in taken out.
fn shape(refusal: &fs_kernel_interfaces::module::Refusal, id: &str) -> String {
    format!("{refusal:?}").replace(id, "<id>")
}

fn field(w: &World, message: &str, name: &str) -> Option<String> {
    let got = common::rt()
        .block_on(w.unit.scoped(&w.kind("messages")).get(message))
        .expect("the message")
        .expect("it is there");
    got.fields.get(name).and_then(|v| v.first().cloned())
}

#[test]
fn the_author_changes_the_body_and_the_edit_is_shown() {
    let w = world();
    let (_, message, _) = talk(&w);
    assert_eq!(field(&w, &message, "editedAt"), None, "not edited yet");
    let done = w
        .run(
            "message.edit",
            "Message",
            &[("id", &message), ("body", "hello again")],
        )
        .expect("the author edits");
    assert_eq!(done.text, "message-edited");
    assert_eq!(field(&w, &message, "body").as_deref(), Some("hello again"));
    assert!(
        field(&w, &message, "editedAt").is_some(),
        "the edit is shown"
    );
}

#[test]
fn another_participant_gets_the_answer_of_an_unknown_id_and_nothing_changes() {
    let w = world();
    let (_, message, friend) = talk(&w);
    let refused = w
        .run_as(
            &friend,
            fs_kernel_interfaces::module::Actor::Person,
            "message.edit",
            "Message",
            &[("id", &message), ("body", "not yours")],
        )
        .unwrap_err();
    let unknown = w
        .run(
            "message.edit",
            "Message",
            &[("id", "no-such-message"), ("body", "x")],
        )
        .unwrap_err();
    assert_eq!(refused.status(), unknown.status());
    assert_eq!(refused.kind(), unknown.kind());
    // the text is the same too, with the id the caller put in (nothing of the message, the author or the talk is in it)
    assert_eq!(
        shape(&refused, &message),
        shape(&unknown, "no-such-message")
    );

    assert_eq!(field(&w, &message, "body").as_deref(), Some("hello"));
    assert_eq!(field(&w, &message, "editedAt"), None);
}

#[test]
fn a_body_is_checked_as_a_send_checks_it() {
    let w = world();
    let (_, message, _) = talk(&w);
    for body in ["", "   \n"] {
        assert!(
            w.run(
                "message.edit",
                "Message",
                &[("id", &message), ("body", body)]
            )
            .is_err(),
            "{body:?}"
        );
    }
    let long = "x".repeat(20_001);
    assert!(
        w.run(
            "message.edit",
            "Message",
            &[("id", &message), ("body", &long)]
        )
        .is_err()
    );
    assert_eq!(field(&w, &message, "body").as_deref(), Some("hello"));
}

#[test]
fn an_ai_seat_never_edits() {
    let w = world();
    let (_, message, _) = talk(&w);
    let refused = w.run_as(
        &w.owner,
        fs_kernel_interfaces::module::Actor::Bot,
        "message.edit",
        "Message",
        &[("id", &message), ("body", "by a bot")],
    );
    assert!(
        format!("{:?}", refused.unwrap_err()).contains("a person's own"),
        "the bot seat is told the word is a person's own"
    );
    assert_eq!(field(&w, &message, "body").as_deref(), Some("hello"));
}

#[test]
fn a_person_who_is_not_in_the_talk_gets_the_answer_of_an_unknown_id() {
    let w = world();
    let (_, message, _) = talk(&w);
    let stranger = person(ObjectId::new());
    let refused = w
        .run_as(
            &stranger,
            fs_kernel_interfaces::module::Actor::Person,
            "message.edit",
            "Message",
            &[("id", &message), ("body", "from outside")],
        )
        .unwrap_err();
    let unknown = w
        .run(
            "message.edit",
            "Message",
            &[("id", "no-such-message"), ("body", "x")],
        )
        .unwrap_err();
    assert_eq!(refused.status(), unknown.status());
    assert_eq!(refused.kind(), unknown.kind());
    // the text is the same too, with the id the caller put in (nothing of the message, the author or the talk is in it)
    assert_eq!(
        shape(&refused, &message),
        shape(&unknown, "no-such-message")
    );
    assert_eq!(field(&w, &message, "body").as_deref(), Some("hello"));
}
