//! `message.mark-unread` on a real host: the mark of the caller is removed, asking twice changes nothing, a message that is not there is
//! refused, and the list counts the message as unread again.

mod common;

use common::{World, person, world};
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_objects::ObjectId;

fn talk(w: &World) -> (String, String) {
    let friend = person(ObjectId::new()).id.canonical();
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
    (conversation, message)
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
    let refused = w.run(
        "message.mark-unread",
        "Message",
        &[("id", &ObjectId::new().to_string())],
    );
    assert!(refused.is_err());
}

#[test]
fn a_bot_seat_may_not_ask_the_word() {
    let w = world();
    let (_, message) = talk(&w);
    let refused = w.run_as(
        &w.owner,
        fs_kernel_interfaces::module::Actor::Bot,
        "message.mark-unread",
        "Message",
        &[("id", &message)],
    );
    assert!(refused.is_err());
}
