//! Who is in a conversation: adding, removing and leaving, on a real host.

#![allow(clippy::result_large_err)]

mod common;

use common::{World, person, world};
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_objects::ObjectId;

fn other() -> String {
    person(ObjectId::new()).id.canonical()
}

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

#[test]
fn a_person_is_added_once_and_a_removed_stay_is_closed_not_deleted() {
    let w = world();
    let (friend, newcomer) = (other(), other());
    let c = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    w.run(
        "conversation.add-participant",
        "Conversation",
        &[("id", &c), ("person", &newcomer), ("shareHistory", "true")],
    )
    .expect("a participant adds a person");
    let twice = w.run(
        "conversation.add-participant",
        "Conversation",
        &[("id", &c), ("person", &newcomer)],
    );
    assert!(twice.is_err(), "one open stay per person");
    w.run(
        "conversation.remove-participant",
        "Conversation",
        &[("id", &c), ("person", &friend)],
    )
    .expect("the one who started it removes another");
    let stays = stays_of(&w, &c);
    assert_eq!(stays.len(), 3, "the closed stay stays on record");
    assert!(stays.iter().any(|(p, open)| *p == friend && !open));
    assert!(stays.iter().any(|(p, open)| *p == newcomer && *open));
    let gone = w.run(
        "conversation.remove-participant",
        "Conversation",
        &[("id", &c), ("person", &friend)],
    );
    assert!(
        gone.is_err(),
        "a person who is not in it cannot be removed again"
    );
    // a person who left can be added again: a new stay
    w.run(
        "conversation.add-participant",
        "Conversation",
        &[("id", &c), ("person", &friend)],
    )
    .expect("a re-add makes a new stay");
}

#[test]
fn leaving_ends_what_the_person_may_do_in_the_conversation() {
    let w = world();
    let c = w
        .run("conversation.create", "Conversation", &[("with", &other())])
        .unwrap()
        .record;
    let me = owner_text(&w);
    w.run(
        "conversation.remove-participant",
        "Conversation",
        &[("id", &c), ("person", &me)],
    )
    .expect("anyone can leave");
    let after = w.run(
        "message.send",
        "Message",
        &[("conversation", &c), ("body", "hi")],
    );
    assert!(after.is_err(), "who left is no participant any more");
}

fn owner_text(w: &World) -> String {
    w.owner.id.canonical()
}

/// Two stays of one person that are both open (what two adds at once could leave): seeded straight into the store.
fn seed_second_open_stay(w: &World, conversation: &str, person: &str) {
    seed_open_stay(w, conversation, person, None);
}

/// The same, with `sharedHistory` set, so a shared duplicate can be told from a plain one.
fn seed_open_stay(w: &World, conversation: &str, person: &str, shared: Option<&str>) {
    use fs_record_words::{Fields, RecordUnit as _, Write};
    let mut stay = Fields::new();
    stay.insert("conversation".into(), vec![conversation.to_owned()]);
    stay.insert("person".into(), vec![person.to_owned()]);
    stay.insert("joinedAt".into(), vec!["2026-12-25T10:00:00Z".to_owned()]);
    if let Some(flag) = shared {
        stay.insert("sharedHistory".into(), vec![flag.to_owned()]);
    }
    common::rt()
        .block_on(
            w.unit
                .scoped(&w.kind("memberships"))
                .write(vec![Write::create(stay)]),
        )
        .unwrap();
}

#[test]
fn removing_a_person_closes_every_open_stay_of_theirs() {
    let w = world();
    let friend = other();
    let c = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    seed_second_open_stay(&w, &c, &friend);
    assert_eq!(
        stays_of(&w, &c)
            .iter()
            .filter(|(p, open)| *p == friend && *open)
            .count(),
        2
    );
    w.run(
        "conversation.remove-participant",
        "Conversation",
        &[("id", &c), ("person", &friend)],
    )
    .unwrap();
    assert!(
        stays_of(&w, &c)
            .iter()
            .all(|(p, open)| *p != friend || !open),
        "no open stay of the removed person is left"
    );
}

/// The `sharedHistory` flags of every stay of `person` after a remove, smallest record id first.
fn flags_after_remove(w: &World, c: &str, person: &str) -> Vec<Option<String>> {
    w.run(
        "conversation.remove-participant",
        "Conversation",
        &[("id", c), ("person", person)],
    )
    .unwrap();
    let all = common::rt()
        .block_on(w.unit.referencing(
            &fs_kernel_interfaces::object::KindName::parse("Membership").unwrap(),
            "conversation",
            c,
            fs_object_host::Trashed::Without,
        ))
        .unwrap();
    let mut mine: Vec<_> = all
        .iter()
        .filter(|s| s.stored.fields.get("person").unwrap()[0] == person)
        .collect();
    mine.sort_by(|a, b| a.stored.id.cmp(&b.stored.id));
    mine.iter()
        .map(|s| {
            s.stored
                .fields
                .get("sharedHistory")
                .and_then(|v| v.first().cloned())
        })
        .collect()
}

/// Several rounds, because the record ids are random: the shared stay is the smallest id in some rounds and a larger one in others,
/// and after the remove NO stay of the person may show history, in either order.
fn assert_no_history_after_remove(seeds: &[&str]) {
    for _ in 0..8 {
        let w = world();
        let friend = other();
        let c = w
            .run("conversation.create", "Conversation", &[("with", &friend)])
            .unwrap()
            .record;
        for flag in seeds {
            seed_open_stay(&w, &c, &friend, Some(flag));
        }
        let flags = flags_after_remove(&w, &c, &friend);
        assert!(flags.len() > seeds.len());
        assert!(
            flags.iter().all(|f| f.as_deref() == Some("false")),
            "false wins: no stay of the person shows history after the remove, whatever the id order: {flags:?}"
        );
    }
}

#[test]
fn removing_a_person_with_a_shared_duplicate_leaves_no_history_on_any_stay() {
    // the first stay (made by the conversation itself) is narrow; the seeded one is shared
    assert_no_history_after_remove(&["true"]);
}

#[test]
fn removing_a_person_narrows_a_shared_survivor_beside_a_narrower_duplicate() {
    assert_no_history_after_remove(&["false", "true", "true"]);
}

#[test]
fn share_history_is_a_strict_flag() {
    let w = world();
    let c = w
        .run("conversation.create", "Conversation", &[("with", &other())])
        .unwrap()
        .record;
    for bad in ["yes", "1", "TRUE", ""] {
        let refused = w.run(
            "conversation.add-participant",
            "Conversation",
            &[("id", &c), ("person", &other()), ("shareHistory", bad)],
        );
        if bad.is_empty() {
            continue; // an empty value is the same as not given
        }
        assert!(refused.is_err(), "{bad:?} is no flag");
    }
    w.run(
        "conversation.add-participant",
        "Conversation",
        &[("id", &c), ("person", &other()), ("shareHistory", "false")],
    )
    .expect("false is a flag");
}
