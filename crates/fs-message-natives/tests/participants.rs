//! Who is in a conversation: adding, removing and leaving, on a real host.

mod common;

use common::{World, person, world};
use fs_kernel_types::BasicValue as _;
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
