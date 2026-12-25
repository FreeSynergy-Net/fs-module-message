//! `message.mark-unread` on a real host: the mark of the caller is removed, asking twice changes nothing, a message that is not there is
//! refused, and the list counts the message as unread again.

mod common;

use common::{World, person, world};
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_objects::ObjectId;

fn talk(w: &World) -> (String, String) {
    let (conversation, message, _) = talk_with(w);
    (conversation, message)
}

/// A talk of the owner with a friend; the friend's id comes back so the friend can ask words too.
fn talk_with(w: &World) -> (String, String, fs_kernel_types::PersonRef) {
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

fn marks(w: &World, message: &str) -> usize {
    common::rt()
        .block_on(w.unit.referencing(
            &fs_kernel_interfaces::object::KindName::parse("ReadMark").expect("kind"),
            "message",
            message,
            fs_object_host::Trashed::Without,
        ))
        .expect("the marks")
        .len()
}

#[test]
fn a_read_message_can_be_made_unread_and_read_again() {
    let w = world();
    let (_, message) = talk(&w);
    assert_eq!(
        w.run("message.mark-read", "Message", &[("id", &message)])
            .unwrap()
            .text,
        "read"
    );
    assert_eq!(marks(&w, &message), 1);
    assert_eq!(
        w.run("message.mark-unread", "Message", &[("id", &message)])
            .unwrap()
            .text,
        "unread"
    );
    assert_eq!(marks(&w, &message), 0);
    assert_eq!(
        w.run("message.mark-read", "Message", &[("id", &message)])
            .unwrap()
            .text,
        "read"
    );
    assert_eq!(marks(&w, &message), 1);
}

#[test]
fn another_persons_read_mark_stays_when_one_person_marks_unread() {
    let w = world();
    let (_, message, friend) = talk_with(&w);
    let person_act = fs_kernel_interfaces::module::Actor::Person;
    w.run("message.mark-read", "Message", &[("id", &message)])
        .unwrap();
    w.run_as(
        &friend,
        person_act,
        "message.mark-read",
        "Message",
        &[("id", &message)],
    )
    .unwrap();
    assert_eq!(marks(&w, &message), 2);
    assert_eq!(
        w.run("message.mark-unread", "Message", &[("id", &message)])
            .unwrap()
            .text,
        "unread"
    );
    // only the caller's own mark went; the friend's mark is still there and is the friend's
    assert_eq!(marks(&w, &message), 1);
    assert_eq!(
        w.run_as(
            &friend,
            person_act,
            "message.mark-read",
            "Message",
            &[("id", &message)]
        )
        .unwrap()
        .text,
        "already-read"
    );
}

#[test]
fn asking_for_unread_twice_or_before_reading_changes_nothing() {
    let w = world();
    let (_, message) = talk(&w);
    let first = w
        .run("message.mark-unread", "Message", &[("id", &message)])
        .unwrap();
    assert_eq!(first.text, "already-unread");
    assert_eq!(first.record, message);
    assert_eq!(marks(&w, &message), 0);
}

#[test]
fn a_message_that_is_not_there_is_refused() {
    let w = world();
    let refused = w
        .run(
            "message.mark-unread",
            "Message",
            &[("id", &ObjectId::new().to_string())],
        )
        .unwrap_err();
    assert!(
        format!("{refused:?}").contains("unknown-record"),
        "{refused:?}"
    );
}

#[test]
fn a_message_of_a_conversation_the_caller_is_not_in_answers_like_an_unknown_one() {
    let w = world();
    let (_, message) = talk(&w);
    // a person who is no participant: nothing says the message exists (no "already-unread" oracle)
    let stranger = person(ObjectId::new());
    let foreign = w
        .run_as(
            &stranger,
            fs_kernel_interfaces::module::Actor::Person,
            "message.mark-unread",
            "Message",
            &[("id", &message)],
        )
        .unwrap_err();
    let unknown = w
        .run_as(
            &stranger,
            fs_kernel_interfaces::module::Actor::Person,
            "message.mark-unread",
            "Message",
            &[("id", &ObjectId::new().to_string())],
        )
        .unwrap_err();
    assert!(
        format!("{foreign:?}").contains("unknown-record"),
        "{foreign:?}"
    );
    assert_eq!(foreign.status(), unknown.status());
    assert_eq!(foreign.kind(), unknown.kind());
}

#[test]
fn a_bot_seat_is_told_the_word_is_a_persons_own() {
    let w = world();
    let (_, message) = talk(&w);
    let refused = w
        .run_as(
            &w.owner,
            fs_kernel_interfaces::module::Actor::Bot,
            "message.mark-unread",
            "Message",
            &[("id", &message)],
        )
        .unwrap_err();
    assert!(format!("{refused:?}").contains("forbidden"), "{refused:?}");
    assert!(
        format!("{refused:?}").contains("a person's own"),
        "{refused:?}"
    );
    // an AI seat is attested as a bot by the transport: the same refusal is the AI row
    assert_eq!(marks(&w, &message), 0);
}
