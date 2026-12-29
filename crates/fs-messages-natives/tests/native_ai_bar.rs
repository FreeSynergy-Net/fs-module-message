//! The AI bar of the natives: the facts the crate exports say `Barred` where the kind bars an AI, and a native that declares itself weaker than
//! its kind is refused by the host at start (`host.start.native-weaker`).

mod common;

#[test]
fn a_native_open_to_an_ai_is_refused_when_the_host_starts() {
    let refused = common::start_with_open_natives()
        .err()
        .expect("the host must not start");
    assert_eq!(refused.says, "host.start.native-weaker");
    assert!(
        fs_messages_natives::facts(&common::world().hosted, None)
            .expect("facts")
            .iter()
            .all(
                |fact| fact.human_only || fact.ai == fs_kernel_interfaces::module::AiAccess::Barred
            ),
        "every native the crate declares is barred for an AI like its kind"
    );
}

#[test]
fn the_object_of_every_word_is_the_kind_of_its_key_prefix() {
    let world = common::world();
    let facts = fs_messages_natives::facts(&world.hosted, None).expect("facts");
    assert_eq!(facts.len(), 12);
    for fact in &facts {
        let key = fact.key.to_string();
        let prefix = key.split('.').next().expect("a prefix");
        let hosted = world
            .hosted
            .iter()
            .find(|h| h.key == prefix)
            .expect("a kind of the prefix");
        assert_eq!(
            fact.kind.to_string(),
            hosted.kind.description().name.clone(),
            "{key}"
        );
    }
}

#[test]
fn the_ceilings_of_the_sheet_decide_which_native_is_open_to_an_ai() {
    use fs_kernel_interfaces::module::AiAccess as Bar;
    use fs_object_host::{AiAccess, AiCeilings};
    use std::collections::BTreeMap;

    let world = common::world();
    // the sheet as shipped: the kinds say read or no, so every native is barred, except the draft the sheet opens to an AI (writing a
    // draft is an AI's job; sending it is the person's, and `draft.send` is human-only)
    let shipped =
        fs_messages_natives::facts(&world.hosted, Some(&common::sheet_ceilings(&world.hosted)))
            .expect("facts");
    assert!(shipped.iter().all(|fact| {
        fact.human_only || fact.ai == Bar::Barred || fact.key.to_string() == "draft.create"
    }));
    // a sheet whose Message kind opens writes to an AI: the words of that kind that an AI may send are open, the Conversation words stay barred
    let by_type = BTreeMap::from([
        ("Message".to_owned(), AiAccess::Write),
        ("Conversation".to_owned(), AiAccess::No),
    ]);
    let opened =
        fs_messages_natives::facts(&world.hosted, Some(&AiCeilings::of(by_type))).expect("facts");
    for fact in &opened {
        let key = fact.key.to_string();
        if key.starts_with("conversation.") {
            assert_eq!(fact.ai, Bar::Barred, "{key} stays barred");
        }
    }
    assert!(
        opened
            .iter()
            .any(|fact| fact.key.to_string().starts_with("message.") && fact.ai == Bar::Open),
        "a word of the opened kind is open to an AI"
    );
}

#[test]
fn the_shipped_sheet_lets_an_ai_read_the_three_kinds_and_write_none() {
    use fs_kernel_interfaces::module::Initiator;
    let world = common::world();
    let ceilings = common::sheet_ceilings(&world.hosted);
    for kind in ["Conversation", "Membership", "Message"] {
        assert!(
            ceilings.admits_read(kind, Initiator::Ai),
            "{kind} is read for an AI"
        );
        for word in ["send", "create", "edit", "add-participant", "mark-read"] {
            assert!(
                !ceilings.admits_write(kind, word, Initiator::Ai),
                "{kind}.{word} stays barred for an AI"
            );
        }
    }
    assert!(
        !ceilings.admits_read("ReadMark", Initiator::Ai),
        "a read mark is the reader's own: no AI reads it"
    );
}
