//! The guard of the pairs: nobody is written into a new pair, or into a talk of two, against a block; with no guard attached the words that
//! need one refuse (fail closed).

#![allow(clippy::result_large_err)]

mod common;

use std::sync::Arc;

use common::chat::{conversations, other, send_many};
use common::{FakeGuard, world, world_guarded};
use fs_messages_natives::Limits;

fn guarded() -> (common::World, Arc<FakeGuard>) {
    let w = world();
    let guard = w.guard.clone();
    (w, guard)
}

#[test]
fn with_no_guard_a_new_pair_and_the_whole_send_many_are_refused_and_notes_to_oneself_still_work() {
    let w = world_guarded(&Limits::shipped(), None);
    let friend = other();
    let refused = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap_err();
    assert!(format!("{refused:?}").contains("message.pair-guard-missing"));
    let refused = send_many(&w, &friend, "hello").unwrap_err();
    assert!(refused.contains("message.pair-guard-missing"), "{refused}");
    assert_eq!(conversations(&w).len(), 0, "nothing was written");
    // a conversation with nobody else asks nobody
    w.run("conversation.create", "Conversation", &[("title", "notes")])
        .expect("notes to oneself");
}

#[test]
fn the_callers_own_block_is_said_plainly_and_a_block_by_the_other_is_the_uniform_refusal() {
    let (w, guard) = guarded();
    let (mine, theirs, free) = (other(), other(), other());
    guard.you_blocked.lock().unwrap().push(mine.clone());
    guard.blocked_you.lock().unwrap().push(theirs.clone());
    let answer = send_many(&w, &format!("{mine}\n{theirs}\n{free}"), "hello").unwrap();
    let rows: Vec<&str> = answer.lines().skip(1).collect();
    assert_eq!(rows.len(), 2, "{answer}");
    assert!(
        rows[0].ends_with("message.you-blocked-this-person"),
        "{rows:?}"
    );
    assert!(
        rows[1].ends_with("message.recipient-not-reachable"),
        "{rows:?}"
    );
    assert_eq!(
        conversations(&w).len(),
        1,
        "only the free person got a pair"
    );
    // conversation.create says the same, one by one
    let own = w
        .run("conversation.create", "Conversation", &[("with", &mine)])
        .unwrap_err();
    assert!(format!("{own:?}").contains("message.you-blocked-this-person"));
    let theirs_refused = w
        .run("conversation.create", "Conversation", &[("with", &theirs)])
        .unwrap_err();
    let text = format!("{theirs_refused:?}");
    assert!(text.contains("message.recipient-not-reachable"), "{text}");
    assert!(
        !text.contains("block"),
        "the other's block never shows: {text}"
    );
}

#[test]
fn a_block_in_either_direction_refuses_create_before_the_untitled_pair_is_reused() {
    let (w, guard) = guarded();
    let friend = other();
    let made = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    // the caller blocked the other: the guard's plain answer, not a reuse
    guard.you_blocked.lock().unwrap().push(friend.clone());
    let own = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap_err();
    let text = format!("{own:?}");
    assert!(text.contains("message.you-blocked-this-person"), "{text}");
    assert!(!text.contains("conversation-reused"), "{text}");
    guard.you_blocked.lock().unwrap().clear();
    // the other blocked the caller: the uniform refusal, no hint of the pair
    guard.blocked_you.lock().unwrap().push(friend.clone());
    let theirs = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap_err();
    let text = format!("{theirs:?}");
    assert!(text.contains("message.recipient-not-reachable"), "{text}");
    assert!(!text.contains("conversation-reused"), "{text}");
    assert!(
        !text.contains("block"),
        "the other's block never shows: {text}"
    );
    // lifted: the same untitled pair comes back
    guard.blocked_you.lock().unwrap().clear();
    let again = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    assert_eq!(again, made);
}

#[test]
fn one_call_to_the_guard_asks_about_the_whole_list() {
    let (w, guard) = guarded();
    send_many(
        &w,
        &format!("{}\n{}\n{}\n{}", other(), other(), other(), other()),
        "hi",
    )
    .unwrap();
    assert_eq!(
        *guard.asked.lock().unwrap(),
        [4],
        "ONE batch call, never one per line"
    );
}

#[test]
fn a_block_that_comes_after_the_pair_stops_the_sends_into_it_and_lifting_it_opens_it_again() {
    let (w, guard) = guarded();
    let friend = other();
    send_many(&w, &friend, "first").unwrap();
    let (c, _) = conversations(&w).remove(0);
    let send = |body: &str| {
        w.run(
            "message.send",
            "Message",
            &[("conversation", &c), ("body", body)],
        )
    };
    send("second").expect("no block yet");
    guard.blocked_you.lock().unwrap().push(friend.clone());
    let refused = send("third").unwrap_err();
    assert!(format!("{refused:?}").contains("message.recipient-not-reachable"));
    guard.blocked_you.lock().unwrap().clear();
    guard.you_blocked.lock().unwrap().push(friend);
    let own = send("fourth").unwrap_err();
    assert!(format!("{own:?}").contains("message.you-blocked-this-person"));
    guard.you_blocked.lock().unwrap().clear();
    send("fifth").expect("the block is lifted");
}

#[test]
fn a_talk_of_three_is_not_asked_about_on_a_send() {
    let (w, guard) = guarded();
    let group = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &other()), ("with", &other()), ("title", "plans")],
        )
        .unwrap()
        .record;
    let asked_at_creation = guard.asked.lock().unwrap().len();
    w.run(
        "message.send",
        "Message",
        &[("conversation", &group), ("body", "hi")],
    )
    .unwrap();
    assert_eq!(
        guard.asked.lock().unwrap().len(),
        asked_at_creation,
        "groups are a card: no call on a send into one"
    );
}

#[test]
fn adding_a_person_asks_the_guard_so_a_note_to_oneself_cannot_become_a_blocked_talk() {
    let (w, guard) = guarded();
    let notes = w
        .run("conversation.create", "Conversation", &[("title", "notes")])
        .unwrap()
        .record;
    let (theirs, mine, free) = (other(), other(), other());
    guard.blocked_you.lock().unwrap().push(theirs.clone());
    guard.you_blocked.lock().unwrap().push(mine.clone());
    let add = |person: &str| {
        w.run(
            "conversation.add-participant",
            "Conversation",
            &[("id", &notes), ("person", person)],
        )
    };
    let refused = add(&theirs).unwrap_err();
    assert!(format!("{refused:?}").contains("message.recipient-not-reachable"));
    let own = add(&mine).unwrap_err();
    assert!(format!("{own:?}").contains("message.you-blocked-this-person"));
    add(&free).expect("nobody blocks this one");
}
