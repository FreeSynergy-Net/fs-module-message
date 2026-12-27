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
        fs_message_natives::facts(&common::world().hosted, None)
            .expect("facts")
            .iter()
            .all(|fact| fact.ai == fs_kernel_interfaces::module::AiAccess::Barred),
        "every native the crate declares is barred for an AI like its kind"
    );
}

#[test]
fn the_object_of_every_word_is_the_kind_of_its_key_prefix() {
    let world = common::world();
    let facts = fs_message_natives::facts(&world.hosted, None).expect("facts");
    assert_eq!(facts.len(), 8);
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
