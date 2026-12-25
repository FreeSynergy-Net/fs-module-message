//! Shared history belongs to the FIRST stay of a person only: a shared stay shows everything up to its end under the host's sight rule, so a
//! re-add after a gap (also one whose old stay is in the trash) never gets it.

#![allow(clippy::result_large_err)]

mod common;

use common::{World, person, world};
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_objects::ObjectId;

fn other() -> String {
    person(ObjectId::new()).id.canonical()
}

fn stays_of(w: &World, conversation: &str) -> Vec<(String, bool)> {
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
fn shared_history_is_only_for_the_first_stay_of_a_person() {
    let w = world();
    let (friend, newcomer, again) = (other(), other(), other());
    let c = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    let add = |person: &str, share: &str| {
        w.run(
            "conversation.add-participant",
            "Conversation",
            &[("id", &c), ("person", person), ("shareHistory", share)],
        )
    };
    let remove = |person: &str| {
        w.run(
            "conversation.remove-participant",
            "Conversation",
            &[("id", &c), ("person", person)],
        )
        .expect("the one who started it removes");
    };
    // a first stay may share history, and so may a first stay that is a plain one
    add(&newcomer, "true").expect("the first stay may share history");
    add(&again, "false").expect("a plain first stay");
    // after a gap (the stay was closed) a new stay never shares history, with or without a plain stay before
    remove(&newcomer);
    remove(&again);
    for person in [&newcomer, &again] {
        let refused = add(person, "true").unwrap_err();
        assert!(
            format!("{refused:?}").contains("first stay"),
            "{person}: {refused:?}"
        );
    }
    assert_eq!(
        stays_of(&w, &c).iter().filter(|(_, open)| *open).count(),
        2,
        "only the owner and the friend are in; the refused adds wrote nothing"
    );
    // the plain re-add still works, and it is not shared
    add(&newcomer, "false").expect("a plain re-add");
}

#[test]
fn a_stay_in_the_trash_still_counts_as_a_first_stay_that_was_had() {
    use fs_record_words::{RecordUnit as _, Write, WriteKind};
    let w = world();
    let (friend, newcomer) = (other(), other());
    let c = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    let add = |share: &str| {
        w.run(
            "conversation.add-participant",
            "Conversation",
            &[("id", &c), ("person", &newcomer), ("shareHistory", share)],
        )
    };
    add("false").expect("a plain first stay");
    w.run(
        "conversation.remove-participant",
        "Conversation",
        &[("id", &c), ("person", &newcomer)],
    )
    .expect("the stay is closed");
    // no served word can trash a membership (`sets = []`), so the trash is written straight into the store
    let kind = fs_kernel_interfaces::object::KindName::parse("Membership").unwrap();
    let all = common::rt()
        .block_on(
            w.unit
                .referencing(&kind, "conversation", &c, fs_object_host::Trashed::Without),
        )
        .unwrap();
    let old = all
        .iter()
        .find(|s| s.stored.fields.get("person").unwrap()[0] == newcomer)
        .expect("the closed stay");
    common::rt()
        .block_on(w.unit.scoped(&w.kind("memberships")).write(vec![Write::on(
            &old.stored.id,
            &old.stored.revision,
            WriteKind::Trash(true),
        )]))
        .unwrap();
    let refused = add("true").unwrap_err();
    assert!(format!("{refused:?}").contains("first stay"), "{refused:?}");
}
