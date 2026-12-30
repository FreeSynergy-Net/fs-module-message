//! `message.react` and `message.unreact` on a real host: one reaction per (message, person, emoji), asking twice changes nothing, only the
//! caller's own reaction goes, a message the caller does not see answers like an unknown id, a bot seat is told the word is a person's own.

mod common;

use common::{World, person, world};
use fs_kernel_interfaces::module::Actor;
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_objects::ObjectId;

/// A talk of the owner with a friend and one message; the message id and the friend.
fn talk(w: &World) -> (String, fs_kernel_types::PersonRef) {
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
    (message, person(friend_id))
}

fn reactions(w: &World, message: &str) -> Vec<(String, String)> {
    let kind = fs_kernel_interfaces::object::KindName::parse("Reaction").expect("kind");
    common::rt()
        .block_on(
            w.unit
                .referencing(&kind, "message", message, fs_object_host::Trashed::Without),
        )
        .expect("the reactions")
        .iter()
        .map(|r| {
            let f = &r.stored.fields;
            (f["actor"][0].clone(), f["emoji"][0].clone())
        })
        .collect()
}

fn react(w: &World, message: &str, emoji: &str) -> fs_kernel_interfaces::module::Applied {
    w.run(
        "message.react",
        "Message",
        &[("id", message), ("emoji", emoji)],
    )
    .expect("the reaction goes through")
}

#[test]
fn a_reaction_is_made_once_and_taken_back() {
    let w = world();
    let (message, _) = talk(&w);
    assert_eq!(react(&w, &message, "👍").text, "reacted");
    assert_eq!(reactions(&w, &message).len(), 1);
    assert_eq!(react(&w, &message, "👍").text, "already-reacted");
    assert_eq!(
        reactions(&w, &message).len(),
        1,
        "asking twice changes nothing"
    );
    assert_eq!(react(&w, &message, "❤️").text, "reacted");
    assert_eq!(
        reactions(&w, &message).len(),
        2,
        "another emoji is another reaction"
    );
    let gone = w
        .run(
            "message.unreact",
            "Message",
            &[("id", &message), ("emoji", "👍")],
        )
        .unwrap();
    assert_eq!(gone.text, "unreacted");
    let left = reactions(&w, &message);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].1, "❤️");
    let again = w
        .run(
            "message.unreact",
            "Message",
            &[("id", &message), ("emoji", "👍")],
        )
        .unwrap();
    assert_eq!(again.text, "not-reacted");
}

#[test]
fn only_the_callers_own_reaction_goes() {
    let w = world();
    let (message, friend) = talk(&w);
    react(&w, &message, "👍");
    let theirs = w
        .run_as(
            &friend,
            Actor::Person,
            "message.react",
            "Message",
            &[("id", &message), ("emoji", "👍")],
        )
        .unwrap();
    assert_eq!(
        theirs.text, "reacted",
        "the same emoji of another person is its own reaction"
    );
    assert_eq!(reactions(&w, &message).len(), 2);
    w.run(
        "message.unreact",
        "Message",
        &[("id", &message), ("emoji", "👍")],
    )
    .unwrap();
    let left = reactions(&w, &message);
    assert_eq!(left.len(), 1, "the friend's reaction stays");
    assert_eq!(
        w.run_as(
            &friend,
            Actor::Person,
            "message.react",
            "Message",
            &[("id", &message), ("emoji", "👍")],
        )
        .unwrap()
        .text,
        "already-reacted"
    );
}

#[test]
fn a_message_that_is_not_there_or_not_seen_answers_alike() {
    let w = world();
    let (message, _) = talk(&w);
    let stranger = person(ObjectId::new());
    for word in ["message.react", "message.unreact"] {
        let foreign = w
            .run_as(
                &stranger,
                Actor::Person,
                word,
                "Message",
                &[("id", &message), ("emoji", "👍")],
            )
            .unwrap_err();
        let unknown = w
            .run_as(
                &stranger,
                Actor::Person,
                word,
                "Message",
                &[("id", &ObjectId::new().to_string()), ("emoji", "👍")],
            )
            .unwrap_err();
        assert!(
            format!("{foreign:?}").contains("unknown-record"),
            "{word}: {foreign:?}"
        );
        assert_eq!(foreign.status(), unknown.status(), "{word}");
        assert_eq!(foreign.kind(), unknown.kind(), "{word}");
    }
    assert_eq!(
        reactions(&w, &message),
        Vec::new(),
        "a stranger writes nothing"
    );
}

#[test]
fn the_emoji_is_given_short_and_without_control_characters() {
    let w = world();
    let (message, _) = talk(&w);
    for bad in [
        "",
        "   ",
        "line\nbreak",
        "\u{202E}👍",
        "👍\u{200F}",
        "\u{FEFF}👍",
        "👍\u{2066}",
        "👍\u{200B}",
        &"x".repeat(33),
    ] {
        let refused = w
            .run(
                "message.react",
                "Message",
                &[("id", &message), ("emoji", bad)],
            )
            .unwrap_err();
        assert!(
            format!("{refused:?}").contains("bad"),
            "{bad:?}: {refused:?}"
        );
    }
    assert_eq!(reactions(&w, &message), Vec::new());
    // the parts of emoji sequences stay: the joiner, the variation selector, the tag characters of a subdivision flag
    let england = "\u{1F3F4}\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}";
    assert_eq!(react(&w, &message, england).text, "reacted");
    let flag = "🏳️‍🌈";
    assert_eq!(
        react(&w, &message, flag).text,
        "reacted",
        "a joined emoji is one reaction"
    );
}

#[test]
fn a_bot_seat_is_told_the_word_is_a_persons_own() {
    let w = world();
    let (message, _) = talk(&w);
    for word in ["message.react", "message.unreact"] {
        let refused = w
            .run_as(
                &w.owner,
                Actor::Bot,
                word,
                "Message",
                &[("id", &message), ("emoji", "👍")],
            )
            .unwrap_err();
        assert!(
            format!("{refused:?}").contains("forbidden"),
            "{word}: {refused:?}"
        );
        assert!(
            format!("{refused:?}").contains("a person's own"),
            "{word}: {refused:?}"
        );
    }
    assert_eq!(reactions(&w, &message), Vec::new());
}
