//! `message.forward` on a real host: a NEW message of the caller that names the original and its author; the same gates as `message.send`
//! (the target conversation, the guard of the pairs); a message the caller does not see answers like an unknown id.

mod common;

use common::{World, person, world, world_guarded};
use fs_kernel_interfaces::module::Actor;
use fs_kernel_types::BasicValue as _;
use fs_message_natives::Limits;
use fs_objects::ObjectId;
use std::sync::Arc;

/// A conversation of `w.owner` with a new person; the conversation and the person.
fn talk_with_new(w: &World) -> (String, fs_kernel_types::PersonRef) {
    let id = ObjectId::new();
    let who = person(id).id.canonical();
    let conversation = w
        .run("conversation.create", "Conversation", &[("with", &who)])
        .expect("the conversation is made")
        .record;
    (conversation, person(id))
}

fn send_as(w: &World, who: &fs_kernel_types::PersonRef, conversation: &str, body: &str) -> String {
    w.run_as(
        who,
        Actor::Person,
        "message.send",
        "Message",
        &[("conversation", conversation), ("body", body)],
    )
    .expect("the message goes out")
    .record
}

#[allow(clippy::result_large_err)]
fn forward(
    w: &World,
    who: &fs_kernel_types::PersonRef,
    id: &str,
    to: &str,
) -> Result<fs_kernel_interfaces::module::Applied, fs_kernel_interfaces::module::Refusal> {
    w.run_as(
        who,
        Actor::Person,
        "message.forward",
        "Message",
        &[("id", id), ("conversation", to)],
    )
}

fn field(w: &World, id: &str, name: &str) -> Option<String> {
    w.get(&w.kind("messages"), id)
        .and_then(|m| m.fields.get(name).and_then(|v| v.first()).cloned())
}

#[test]
fn a_forwarded_message_is_new_and_names_where_it_came_from() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let (second, _other) = talk_with_new(&w);
    let original = send_as(&w, &friend, &first, "the plan is on friday");
    let made = forward(&w, &w.owner, &original, &second).expect("forwarded");
    assert_eq!(made.text, "message-forwarded");
    assert_ne!(made.record, original, "a NEW message");
    let id = made.record;
    assert_eq!(
        field(&w, &id, "body").as_deref(),
        Some("the plan is on friday")
    );
    assert_eq!(field(&w, &id, "context").as_deref(), Some(second.as_str()));
    assert_eq!(
        field(&w, &id, "author"),
        Some(w.owner.id.canonical()),
        "the author of the new message is the caller"
    );
    assert_eq!(field(&w, &id, "forwardedFrom"), Some(original.clone()));
    assert_eq!(
        field(&w, &id, "forwardedAuthor"),
        Some(friend.id.canonical()),
        "the original author is named"
    );
    assert_eq!(
        field(&w, &original, "forwardedFrom"),
        None,
        "the original stays untouched"
    );
}

#[test]
fn a_conversation_the_caller_is_not_in_answers_like_one_that_is_not_there() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let original = send_as(&w, &friend, &first, "hello");
    // a conversation of two other people
    let a = person(ObjectId::new());
    let b = person(ObjectId::new());
    let foreign = w
        .run_as(
            &a,
            Actor::Person,
            "conversation.create",
            "Conversation",
            &[("with", &b.id.canonical())],
        )
        .expect("a foreign talk")
        .record;
    let refused = forward(&w, &w.owner, &original, &foreign).unwrap_err();
    let unknown = forward(&w, &w.owner, &original, &ObjectId::new().to_string()).unwrap_err();
    assert!(
        format!("{refused:?}").contains("unknown-record"),
        "{refused:?}"
    );
    assert_eq!(refused.status(), unknown.status());
    assert_eq!(refused.kind(), unknown.kind());
}

#[test]
fn a_message_the_caller_does_not_see_answers_like_an_unknown_id() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let (second, _) = talk_with_new(&w);
    let original = send_as(&w, &friend, &first, "private");
    let stranger = person(ObjectId::new());
    // the stranger is not in `first`; they have their own talk to forward into
    let theirs = w
        .run_as(
            &stranger,
            Actor::Person,
            "conversation.create",
            "Conversation",
            &[("with", &person(ObjectId::new()).id.canonical())],
        )
        .expect("their talk")
        .record;
    let foreign = forward(&w, &stranger, &original, &theirs).unwrap_err();
    let unknown = forward(&w, &stranger, &ObjectId::new().to_string(), &theirs).unwrap_err();
    assert!(
        format!("{foreign:?}").contains("unknown-record"),
        "{foreign:?}"
    );
    assert_eq!(foreign.status(), unknown.status());
    assert_eq!(foreign.kind(), unknown.kind());
    let _ = second;
}

#[test]
fn a_bot_seat_is_told_the_word_is_a_persons_own() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let (second, _) = talk_with_new(&w);
    let original = send_as(&w, &friend, &first, "hello");
    let refused = w
        .run_as(
            &w.owner,
            Actor::Bot,
            "message.forward",
            "Message",
            &[("id", &original), ("conversation", &second)],
        )
        .unwrap_err();
    assert!(format!("{refused:?}").contains("forbidden"), "{refused:?}");
}

#[test]
fn a_block_stops_a_forward_into_a_talk_of_two() {
    let fake = Arc::new(common::FakeGuard::default());
    let w = world_guarded(&Limits::shipped(), Some(fake.clone()));
    let (first, friend) = talk_with_new(&w);
    let (second, other) = talk_with_new(&w);
    let original = send_as(&w, &friend, &first, "hello");
    fake.blocked_you.lock().unwrap().push(other.id.canonical());
    let refused = forward(&w, &w.owner, &original, &second).unwrap_err();
    assert!(
        format!("{refused:?}").contains("not-reachable")
            || format!("{refused:?}").contains("recipient"),
        "{refused:?}"
    );
}

#[test]
fn the_word_takes_only_the_message_and_the_conversation() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let original = send_as(&w, &friend, &first, "hello");
    let extra = w
        .run(
            "message.forward",
            "Message",
            &[("id", &original), ("conversation", &first), ("body", "x")],
        )
        .unwrap_err();
    assert!(format!("{extra:?}").contains("bad"), "{extra:?}");
    let missing = w
        .run("message.forward", "Message", &[("id", &original)])
        .unwrap_err();
    assert!(format!("{missing:?}").contains("bad"), "{missing:?}");
}

/// A message written straight through the unit (what a remote delivery or an AI seat would leave behind): `extra` fields on top of a plain one.
fn seeded(
    w: &World,
    conversation: &str,
    author: &str,
    body: &str,
    extra: &[(&str, &str)],
) -> String {
    let mut fields = fs_record_words::Fields::new();
    for (name, value) in [
        ("context", conversation),
        ("author", author),
        ("body", body),
        ("bodyMediaType", "plain"),
        ("sent", "2026-12-31T00:00:00Z"),
        ("delivery", "sent"),
        ("encryption", "none"),
    ] {
        fields.insert(name.into(), vec![value.to_owned()]);
    }
    for (name, value) in extra {
        fields.insert((*name).into(), vec![(*value).to_owned()]);
    }
    use fs_record_words::RecordUnit as _;
    common::rt()
        .block_on(
            w.unit
                .scoped(&w.kind("messages"))
                .write(vec![fs_record_words::Write::create(fields)]),
        )
        .expect("the message is seeded")
        .object
}

#[test]
fn an_ai_marked_message_stays_ai_marked_when_forwarded() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let (second, _) = talk_with_new(&w);
    let original = seeded(
        &w,
        &first,
        &friend.id.canonical(),
        "written by a machine",
        &[("aiMarked", "true")],
    );
    let made = forward(&w, &w.owner, &original, &second)
        .expect("forwarded")
        .record;
    assert_eq!(field(&w, &made, "aiMarked").as_deref(), Some("true"));
    let plain = send_as(&w, &friend, &first, "by a person");
    let made = forward(&w, &w.owner, &plain, &second)
        .expect("forwarded")
        .record;
    assert_eq!(field(&w, &made, "aiMarked"), None);
}

#[test]
fn a_body_longer_than_a_sent_one_is_not_forwarded() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let (second, _) = talk_with_new(&w);
    let long = "x".repeat(20_001);
    let original = seeded(&w, &first, &friend.id.canonical(), &long, &[]);
    let refused = forward(&w, &w.owner, &original, &second).unwrap_err();
    assert!(format!("{refused:?}").contains("bad"), "{refused:?}");
}

#[test]
fn the_media_type_of_the_original_is_kept() {
    let w = world();
    let (first, friend) = talk_with_new(&w);
    let (second, _) = talk_with_new(&w);
    let original = seeded(
        &w,
        &first,
        &friend.id.canonical(),
        "**bold**",
        &[("bodyMediaType", "markdown")],
    );
    let made = forward(&w, &w.owner, &original, &second)
        .expect("forwarded")
        .record;
    assert_eq!(
        field(&w, &made, "bodyMediaType").as_deref(),
        Some("markdown")
    );
}
