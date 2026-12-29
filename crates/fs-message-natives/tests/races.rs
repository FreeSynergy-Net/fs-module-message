//! Races of the participant words: two asks at once on ONE host, the answer rows state what must hold whichever way they interleave.
//!
//! The host unit is a concrete type, so these rows cannot stop a handler between its read and its write. They run the asks together
//! (`join!` on one runtime: every point where the store yields is a point where the other ask may run) and check the INVARIANT, which must
//! hold for every schedule. A row that passes on a schedule that never interleaved proves nothing by itself: the cards in CHECKLIST.md
//! say a stoppable fake unit (a hook between the read and the write) is still wanted for the exact interleavings.

mod common;

use common::{World, person, world};
use fs_kernel_interfaces::module::{Actor, Applied, Refusal};
use fs_kernel_types::BasicValue as _;
use fs_objects::ObjectId;
use fs_rpc::handled::Parts;

/// One ask of a person. The stamp is taken NOW (so the order of the stamps is the order of the calls); the handler runs when the
/// future is awaited, so two of them can be joined.
fn ask<'a>(
    w: &'a World,
    who: &fs_kernel_types::PersonRef,
    key: &'a str,
    object: &str,
    args: &[(&str, &str)],
) -> impl std::future::Future<Output = Result<Applied, Refusal>> + 'a {
    let sent = common::stamped(who, key, object, args, Actor::Person);
    async move {
        let handlers = Parts::handlers(&w.host);
        let handler = handlers.get(key).expect("a handler");
        handler.run(&w.unit, &sent).await
    }
}

fn text(p: &fs_kernel_types::PersonRef) -> String {
    p.id.canonical()
}

/// (person, open) of every stay of the conversation, closed ones too.
fn stays_of(w: &World, conversation: &str) -> Vec<(String, bool)> {
    use fs_kernel_types::CheckedName as _;
    let all = common::rt()
        .block_on(w.unit.referencing(
            &fs_kernel_interfaces::object::KindName::parse("Membership").unwrap(),
            "conversation",
            conversation,
            fs_object_host::Trashed::Without,
        ))
        .unwrap();
    all.iter()
        .map(|s| {
            let f = &s.stored.fields;
            (
                f.get("person").unwrap()[0].clone(),
                f.get("leftAt")
                    .is_none_or(|v| v.iter().all(String::is_empty)),
            )
        })
        .collect()
}

fn open_of(w: &World, conversation: &str, who: &str) -> usize {
    stays_of(w, conversation)
        .iter()
        .filter(|(p, open)| p == who && *open)
        .count()
}

/// A refusal of a race is a clash or a plain refusal of the rule, never an `internal` answer.
fn is_clean(refusal: &Refusal) -> bool {
    refusal.clash().is_some() || !format!("{:?}", refusal.kind()).contains("internal")
}

fn new_conversation(w: &World, with: &[String]) -> String {
    let args: Vec<(&str, &str)> = with.iter().map(|p| ("with", p.as_str())).collect();
    w.run("conversation.create", "Conversation", &args)
        .expect("a conversation")
        .record
}

/// INVARIANT (M2): at most ONE open stay per person per conversation, whichever way two adds of the same person interleave, and the
/// person is in at the end (an add never leaves them out when it answers yes).
#[test]
fn two_adds_of_the_same_person_at_once_leave_one_open_stay() {
    let w = world();
    let newcomer = person(ObjectId::new());
    let c = new_conversation(&w, &[text(&person(ObjectId::new()))]);
    let (first, second) = common::rt().block_on(async {
        tokio::join!(
            ask(
                &w,
                &w.owner,
                "conversation.add-participant",
                "Conversation",
                &[
                    ("id", &c),
                    ("person", &text(&newcomer)),
                    ("shareHistory", "true")
                ],
            ),
            ask(
                &w,
                &w.owner,
                "conversation.add-participant",
                "Conversation",
                &[
                    ("id", &c),
                    ("person", &text(&newcomer)),
                    ("shareHistory", "false")
                ],
            ),
        )
    });
    for answer in [&first, &second] {
        if let Err(why) = answer {
            assert!(is_clean(why), "a lost race refuses cleanly: {why:?}");
        }
    }
    assert!(
        first.is_ok() || second.is_ok(),
        "at least one of two adds is let through"
    );
    assert_eq!(
        open_of(&w, &c, &text(&newcomer)),
        1,
        "exactly one open stay of the added person"
    );
}

/// INVARIANT: the conversation never holds more than the cap of open stays, whichever way two adds of different persons interleave
/// at the last free place.
#[test]
fn two_adds_at_the_last_free_place_never_pass_the_cap() {
    /// The cap of `conversation.create` / `add-participant` (src/natives/conversation_create.rs, not exported).
    const MAX_PARTICIPANTS: usize = 50;
    let w = world();
    // the creator plus (cap - 2) others: one place is left
    let others: Vec<String> = (0..MAX_PARTICIPANTS - 2)
        .map(|_| text(&person(ObjectId::new())))
        .collect();
    let c = new_conversation(&w, &others);
    let (a, b) = (person(ObjectId::new()), person(ObjectId::new()));
    let (first, second) = common::rt().block_on(async {
        tokio::join!(
            ask(
                &w,
                &w.owner,
                "conversation.add-participant",
                "Conversation",
                &[("id", &c), ("person", &text(&a))],
            ),
            ask(
                &w,
                &w.owner,
                "conversation.add-participant",
                "Conversation",
                &[("id", &c), ("person", &text(&b))],
            ),
        )
    });
    for answer in [&first, &second] {
        if let Err(why) = answer {
            assert!(is_clean(why), "a lost race refuses cleanly: {why:?}");
        }
    }
    let open = stays_of(&w, &c).iter().filter(|(_, open)| *open).count();
    assert!(
        open <= MAX_PARTICIPANTS,
        "{open} open stays, the cap is {MAX_PARTICIPANTS}"
    );
    assert!(
        open >= MAX_PARTICIPANTS - 1,
        "the creator and the others stay in"
    );
}

/// INVARIANT: a person who leaves while the starter removes them at the same time ends with NO open stay, at least one of the two
/// asks says yes, and the other says yes or a clean clash; the closed stay stays on record (never deleted).
#[test]
fn a_removal_racing_a_leave_closes_the_stay_once() {
    let w = world();
    let friend = person(ObjectId::new());
    let c = new_conversation(&w, &[text(&friend)]);
    let before = stays_of(&w, &c).len();
    let (removed, left) = common::rt().block_on(async {
        tokio::join!(
            ask(
                &w,
                &w.owner,
                "conversation.remove-participant",
                "Conversation",
                &[("id", &c), ("person", &text(&friend))],
            ),
            ask(
                &w,
                &friend,
                "conversation.remove-participant",
                "Conversation",
                &[("id", &c), ("person", &text(&friend))],
            ),
        )
    });
    for answer in [&removed, &left] {
        if let Err(why) = answer {
            assert!(is_clean(why), "a lost race refuses cleanly: {why:?}");
        }
    }
    assert!(
        removed.is_ok() || left.is_ok(),
        "the person is out, so one ask said yes"
    );
    assert_eq!(open_of(&w, &c, &text(&friend)), 0, "no open stay is left");
    assert_eq!(
        stays_of(&w, &c).len(),
        before,
        "the stay is closed, never deleted or doubled"
    );
}

/// INVARIANT: the starter leaving while somebody else is removed at the same time never leaves a conversation that nobody can change:
/// whoever is left open is still a participant who may remove (the starter rule falls back to the one who joined first).
#[test]
fn the_starter_leaving_while_removing_another_leaves_someone_in_charge() {
    let w = world();
    let (ann, bob) = (person(ObjectId::new()), person(ObjectId::new()));
    let c = new_conversation(&w, &[text(&ann), text(&bob)]);
    let (_a, _b) = common::rt().block_on(async {
        tokio::join!(
            ask(
                &w,
                &w.owner,
                "conversation.remove-participant",
                "Conversation",
                &[("id", &c), ("person", &text(&w.owner))],
            ),
            ask(
                &w,
                &w.owner,
                "conversation.remove-participant",
                "Conversation",
                &[("id", &c), ("person", &text(&ann))],
            ),
        )
    });
    let open: Vec<String> = stays_of(&w, &c)
        .into_iter()
        .filter(|(_, open)| *open)
        .map(|(p, _)| p)
        .collect();
    assert!(
        open.contains(&text(&bob)),
        "the person nobody removed is still in: {open:?}"
    );
}

/// INVARIANT: two conversations made at once with the same other person are two conversations, each with exactly one open stay for
/// the creator and one for the other person (the conversation and its memberships are ONE write; no stay of one lands in the other).
#[test]
fn two_creates_at_once_make_two_whole_conversations() {
    let w = world();
    let friend = text(&person(ObjectId::new()));
    let (first, second) = common::rt().block_on(async {
        tokio::join!(
            ask(
                &w,
                &w.owner,
                "conversation.create",
                "Conversation",
                &[("with", &friend)]
            ),
            ask(
                &w,
                &w.owner,
                "conversation.create",
                "Conversation",
                &[("with", &friend)]
            ),
        )
    });
    let (first, second) = (
        first.expect("a conversation").record,
        second.expect("a conversation").record,
    );
    assert_ne!(first, second, "two asks, two conversations");
    for c in [&first, &second] {
        assert_eq!(open_of(&w, c, &text(&w.owner)), 1, "the creator once");
        assert_eq!(open_of(&w, c, &friend), 1, "the friend once");
        assert_eq!(stays_of(&w, c).len(), 2, "no other stay");
    }
}

/// INVARIANT: a send racing the sender's removal either is refused or lands as a message that is NOT after the end of the stay: no
/// stored message of the removed person has a `sent` time at or after the `leftAt` of their stay. The removal is stamped FIRST and the
/// send LATER, so a send that passed its membership check before the removal wrote its close would store `sent >= leftAt`.
///
/// A red row is the real race of `message.send`: it checks membership, then writes, and nothing re-checks after the write.
#[test]
#[ignore = "KNOWN RED (A1 13331): the stay check must be a precondition inside the host write transaction; no write-then-trash. Waits for the read-guard of one named record inside the write (card to the object host owner)"]
fn a_send_racing_the_senders_removal_never_lands_after_the_stay_ended() {
    use fs_kernel_types::CheckedName as _;
    let w = world();
    let friend = person(ObjectId::new());
    let c = new_conversation(&w, &[text(&friend)]);
    // the stamps are taken in this order: removal first, send later
    let removal = common::stamped(
        &w.owner,
        "conversation.remove-participant",
        "Conversation",
        &[("id", &c), ("person", &text(&friend))],
        Actor::Person,
    );
    let send = common::stamped(
        &friend,
        "message.send",
        "Message",
        &[("conversation", &c), ("body", "last words")],
        Actor::Person,
    );
    let remover = Parts::handlers(&w.host)
        .get("conversation.remove-participant")
        .expect("a handler");
    let sender = Parts::handlers(&w.host)
        .get("message.send")
        .expect("a handler");
    let (removed, sent) = common::rt().block_on(async {
        tokio::join!(remover.run(&w.unit, &removal), sender.run(&w.unit, &send))
    });
    removed.expect("the starter removes the friend");
    if let Err(why) = &sent {
        assert!(is_clean(why), "a lost race refuses cleanly: {why:?}");
    }
    let stays = common::rt()
        .block_on(w.unit.referencing(
            &fs_kernel_interfaces::object::KindName::parse("Membership").unwrap(),
            "conversation",
            &c,
            fs_object_host::Trashed::Without,
        ))
        .unwrap();
    let left_at = stays
        .iter()
        .filter(|s| {
            s.stored
                .fields
                .get("person")
                .is_some_and(|v| v.first() == Some(&text(&friend)))
        })
        .filter_map(|s| {
            s.stored
                .fields
                .get("leftAt")
                .and_then(|v| v.first().cloned())
        })
        .max()
        .expect("the stay is closed");
    let messages = common::rt()
        .block_on(w.unit.referencing(
            &fs_kernel_interfaces::object::KindName::parse("Message").unwrap(),
            "context",
            &c,
            fs_object_host::Trashed::Without,
        ))
        .unwrap();
    for m in &messages {
        let f = &m.stored.fields;
        if f.get("author")
            .is_some_and(|v| v.first() == Some(&text(&friend)))
        {
            let at = f.get("sent").and_then(|v| v.first()).expect("a sent time");
            assert!(
                *at < left_at,
                "a message of the removed person was stored at {at}, the stay ended at {left_at}"
            );
        }
    }
}
