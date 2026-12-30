//! `mentions` of `message.send` on a real host: the persons the author names become `Mention` objects of the message, each must be a
//! participant, a duplicate is one mention, the list is bounded, and a refused list writes nothing (no message, no mention).

mod common;

use common::{World, person, world};
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_message_natives::MAX_MENTIONS;
use fs_objects::ObjectId;

/// A talk of the owner with a friend: the conversation id and the friend's canonical id.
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
    (conversation, friend)
}

fn count(w: &World, kind: &str, field: &str, id: &str) -> usize {
    let kind = fs_kernel_interfaces::object::KindName::parse(kind).expect("kind");
    common::rt()
        .block_on(
            w.unit
                .referencing(&kind, field, id, fs_object_host::Trashed::Without),
        )
        .expect("the records")
        .len()
}

fn send(w: &World, conversation: &str, mentions: &str) -> Result<String, String> {
    let mut args = vec![("conversation", conversation), ("body", "hello")];
    if !mentions.is_empty() {
        args.push(("mentions", mentions));
    }
    w.run("message.send", "Message", &args)
        .map(|a| a.record)
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn a_participant_named_in_a_message_becomes_a_mention_of_it() {
    let w = world();
    let (conversation, friend) = talk(&w);
    let message = send(&w, &conversation, &friend).expect("sent");
    assert_eq!(count(&w, "Mention", "message", &message), 1);
    assert_eq!(count(&w, "Mention", "person", &friend), 1);
}

#[test]
fn a_message_without_mentions_has_none() {
    let w = world();
    let (conversation, _) = talk(&w);
    let message = send(&w, &conversation, "").expect("sent");
    assert_eq!(count(&w, "Mention", "message", &message), 0);
}

#[test]
fn a_repeated_person_and_blank_lines_are_one_mention() {
    let w = world();
    let (conversation, friend) = talk(&w);
    let list = format!("\n{friend}\n  \n{friend}\n");
    let message = send(&w, &conversation, &list).expect("sent");
    assert_eq!(count(&w, "Mention", "message", &message), 1);
}

#[test]
fn naming_a_person_who_is_no_participant_refuses_the_whole_send() {
    let w = world();
    let (conversation, friend) = talk(&w);
    let stranger = person(ObjectId::new()).id.canonical();
    let list = format!("{friend}\n{stranger}");
    let refused = send(&w, &conversation, &list).unwrap_err();
    assert!(refused.contains("bad-arguments"), "{refused}");
    assert!(refused.contains("no participant"), "{refused}");
    // nothing was written: neither the message nor a mention
    assert_eq!(count(&w, "Mention", "person", &friend), 0);
    assert_eq!(count(&w, "Message", "context", &conversation), 0);
}

#[test]
fn the_list_is_bounded() {
    let w = world();
    let (conversation, _) = talk(&w);
    let many: Vec<String> = (0..=MAX_MENTIONS)
        .map(|_| person(ObjectId::new()).id.canonical())
        .collect();
    let refused = send(&w, &conversation, &many.join("\n")).unwrap_err();
    assert!(refused.contains("bad-arguments"), "{refused}");
    assert_eq!(count(&w, "Message", "context", &conversation), 0);
}
