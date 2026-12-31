//! `message.pin`, `message.unpin`, `message.save` and `message.unsave` on a real host: one pin per message (at most 50 per conversation),
//! one bookmark per (message, person), a message the caller does not see answers like an unknown id, a bot seat is told the word is a
//! person's own, and the sheet says who sees which of the two kinds.

mod common;

use common::{World, person, world};
use fs_kernel_interfaces::module::Actor;
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_message_natives::MOST_PINS;
use fs_objects::ObjectId;

/// A talk of the owner with a friend and one message; the conversation, the message id and the friend.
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
    let message = send(w, &conversation);
    (conversation, message, person(friend_id))
}

fn send(w: &World, conversation: &str) -> String {
    w.run(
        "message.send",
        "Message",
        &[("conversation", conversation), ("body", "hello")],
    )
    .expect("the message goes out")
    .record
}

fn count(w: &World, kind: &str, by: &str, id: &str) -> usize {
    common::rt()
        .block_on(w.unit.referencing(
            &fs_kernel_interfaces::object::KindName::parse(kind).expect("kind"),
            by,
            id,
            fs_object_host::Trashed::Without,
        ))
        .expect("the records")
        .len()
}

fn word(w: &World, key: &str, message: &str) -> String {
    w.run(key, "Message", &[("id", message)])
        .unwrap_or_else(|e| panic!("{key}: {e:?}"))
        .text
}

#[test]
fn a_message_is_pinned_once_and_unpinned() {
    let w = world();
    let (conversation, message, friend) = talk(&w);
    assert_eq!(word(&w, "message.pin", &message), "pinned");
    assert_eq!(count(&w, "Pin", "message", &message), 1);
    assert_eq!(word(&w, "message.pin", &message), "already-pinned");
    let theirs = w
        .run_as(
            &friend,
            Actor::Person,
            "message.pin",
            "Message",
            &[("id", &message)],
        )
        .unwrap();
    assert_eq!(
        theirs.text, "already-pinned",
        "a message holds one pin, whoever asks"
    );
    assert_eq!(count(&w, "Pin", "context", &conversation), 1);
    let off = w
        .run_as(
            &friend,
            Actor::Person,
            "message.unpin",
            "Message",
            &[("id", &message)],
        )
        .unwrap();
    assert_eq!(off.text, "unpinned", "anyone in the conversation may unpin");
    assert_eq!(count(&w, "Pin", "context", &conversation), 0);
    assert_eq!(word(&w, "message.unpin", &message), "not-pinned");
}

#[test]
fn a_conversation_holds_a_bounded_number_of_pins() {
    let w = world();
    let (conversation, first, _) = talk(&w);
    assert_eq!(word(&w, "message.pin", &first), "pinned");
    for _ in 1..MOST_PINS {
        let next = send(&w, &conversation);
        assert_eq!(word(&w, "message.pin", &next), "pinned");
    }
    assert_eq!(count(&w, "Pin", "context", &conversation), MOST_PINS);
    let over = send(&w, &conversation);
    let refused = w
        .run("message.pin", "Message", &[("id", &over)])
        .unwrap_err();
    assert!(format!("{refused:?}").contains("limit"), "{refused:?}");
    assert_eq!(count(&w, "Pin", "context", &conversation), MOST_PINS);
    assert_eq!(word(&w, "message.unpin", &first), "unpinned");
    assert_eq!(
        word(&w, "message.pin", &over),
        "pinned",
        "a freed place is used again"
    );
}

#[test]
fn a_message_is_saved_once_per_person_and_unsaved() {
    let w = world();
    let (_, message, friend) = talk(&w);
    assert_eq!(word(&w, "message.save", &message), "saved");
    assert_eq!(word(&w, "message.save", &message), "already-saved");
    assert_eq!(count(&w, "SavedMessage", "message", &message), 1);
    let theirs = w
        .run_as(
            &friend,
            Actor::Person,
            "message.save",
            "Message",
            &[("id", &message)],
        )
        .unwrap();
    assert_eq!(theirs.text, "saved", "the friend's bookmark is its own");
    assert_eq!(count(&w, "SavedMessage", "message", &message), 2);
    assert_eq!(word(&w, "message.unsave", &message), "unsaved");
    assert_eq!(
        count(&w, "SavedMessage", "message", &message),
        1,
        "the friend's bookmark stays"
    );
    assert_eq!(word(&w, "message.unsave", &message), "not-saved");
    let again = w
        .run_as(
            &friend,
            Actor::Person,
            "message.save",
            "Message",
            &[("id", &message)],
        )
        .unwrap();
    assert_eq!(again.text, "already-saved");
}

#[test]
fn a_message_that_is_not_there_or_not_seen_answers_alike() {
    let w = world();
    let (conversation, message, _) = talk(&w);
    let stranger = person(ObjectId::new());
    for key in [
        "message.pin",
        "message.unpin",
        "message.save",
        "message.unsave",
    ] {
        let foreign = w
            .run_as(
                &stranger,
                Actor::Person,
                key,
                "Message",
                &[("id", &message)],
            )
            .unwrap_err();
        let unknown = w
            .run_as(
                &stranger,
                Actor::Person,
                key,
                "Message",
                &[("id", &ObjectId::new().to_string())],
            )
            .unwrap_err();
        assert!(
            format!("{foreign:?}").contains("unknown-record"),
            "{key}: {foreign:?}"
        );
        assert_eq!(foreign.status(), unknown.status(), "{key}");
        assert_eq!(foreign.kind(), unknown.kind(), "{key}");
    }
    assert_eq!(count(&w, "Pin", "context", &conversation), 0);
    assert_eq!(count(&w, "SavedMessage", "message", &message), 0);
}

#[test]
fn a_bot_seat_is_told_the_word_is_a_persons_own() {
    let w = world();
    let (conversation, message, _) = talk(&w);
    for key in [
        "message.pin",
        "message.unpin",
        "message.save",
        "message.unsave",
    ] {
        let refused = w
            .run_as(&w.owner, Actor::Bot, key, "Message", &[("id", &message)])
            .unwrap_err();
        assert!(
            format!("{refused:?}").contains("forbidden"),
            "{key}: {refused:?}"
        );
    }
    assert_eq!(count(&w, "Pin", "context", &conversation), 0);
    assert_eq!(count(&w, "SavedMessage", "message", &message), 0);
}

#[test]
fn the_words_take_only_the_message() {
    let w = world();
    let (_, message, _) = talk(&w);
    for key in ["message.pin", "message.save"] {
        let refused = w
            .run(key, "Message", &[("id", &message), ("emoji", "x")])
            .unwrap_err();
        assert!(format!("{refused:?}").contains("bad"), "{key}: {refused:?}");
        let missing = w.run(key, "Message", &[]).unwrap_err();
        assert!(format!("{missing:?}").contains("bad"), "{key}: {missing:?}");
    }
}

#[test]
fn the_sheet_says_who_sees_a_pin_and_a_bookmark() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../commands.toml");
    let sheet: toml::Table = std::fs::read_to_string(path)
        .expect("the sheet is there")
        .parse()
        .expect("the sheet is TOML");
    let kinds = sheet["kinds"].as_array().expect("kinds");
    let of = |key: &str| {
        kinds
            .iter()
            .find(|k| k["kind"].as_str() == Some(key))
            .unwrap_or_else(|| panic!("kind {key}"))
    };
    let saved = &of("saved-messages")["sees"].as_array().expect("sees")[0];
    assert_eq!(
        saved["by"].as_str(),
        Some("self"),
        "a bookmark is its owner's"
    );
    assert_eq!(saved["who"].as_str(), Some("person"));
    let pin = &of("pins")["sees"].as_array().expect("sees")[0];
    assert_eq!(pin["by"].as_str(), Some("memberships"));
    assert_eq!(pin["on"].as_str(), Some("context"));
}
