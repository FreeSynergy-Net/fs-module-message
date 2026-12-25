//! `message.send-many` on a real host: one body to many people, each in their own untitled 1:1, found or made; a refused recipient makes
//! nothing (N1); the sender is the caller's seat (N2).

mod common;

use common::chat::{bodies, conversations, other, query, send_many, stays_of, value};
use common::{rt, world};
use fs_kernel_interfaces::module::Actor;
use fs_kernel_types::BasicValue as _;
use fs_message_natives::{FORM_THREAD, Thread};
use fs_object_host::PageSource as _;
use fs_record_words::{Fields, RecordUnit as _, Write};

#[test]
fn a_person_without_a_conversation_gets_one_and_the_message() {
    let w = world();
    let friend = other();
    assert_eq!(
        send_many(&w, &format!("person:{friend}"), "hello").unwrap(),
        "message-sent-many"
    );
    let all = conversations(&w);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].1, "", "an untitled conversation");
    assert_eq!(bodies(&w, &all[0].0), ["hello"]);
    let mut stays = stays_of(&w, &all[0].0);
    stays.sort();
    let mut expected = vec![(w.owner.id.canonical(), true), (friend, true)];
    expected.sort();
    assert_eq!(stays, expected, "both stays are open");
}

#[test]
fn an_existing_untitled_pair_is_reused_and_no_second_conversation_is_made() {
    let w = world();
    let friend = other();
    let made = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .unwrap()
        .record;
    send_many(&w, &friend, "first").unwrap();
    send_many(&w, &format!("person:{friend}"), "second").unwrap();
    let all = conversations(&w);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, made);
    assert_eq!(bodies(&w, &made), ["first", "second"]);
}

#[test]
fn a_titled_conversation_is_never_reused_as_the_pair() {
    let w = world();
    let friend = other();
    w.run(
        "conversation.create",
        "Conversation",
        &[("with", &friend), ("title", "plans")],
    )
    .unwrap();
    send_many(&w, &friend, "hello").unwrap();
    assert_eq!(conversations(&w).len(), 2);
}

#[test]
fn a_conversation_with_only_one_open_stay_is_never_reused() {
    let w = world();
    let friend = other();
    // a half-written pair: the conversation and the stay of the caller, no stay of the friend
    let made = rt()
        .block_on(
            w.unit
                .scoped(&w.kind("conversations"))
                .write(vec![Write::create(Fields::from([
                    ("form".to_owned(), vec!["chat".to_owned()]),
                    ("createdBy".to_owned(), vec![w.owner.id.canonical()]),
                ]))]),
        )
        .unwrap()
        .object;
    rt().block_on(
        w.unit
            .scoped(&w.kind("memberships"))
            .write(vec![Write::create(Fields::from([
                ("conversation".to_owned(), vec![made.clone()]),
                ("person".to_owned(), vec![w.owner.id.canonical()]),
                (
                    "joinedAt".to_owned(),
                    vec!["2026-12-25T10:00:00Z".to_owned()],
                ),
            ]))]),
    )
    .unwrap();
    send_many(&w, &friend, "hello").unwrap();
    let all = conversations(&w);
    assert_eq!(
        all.len(),
        2,
        "the half pair stays as it is, a new pair is made"
    );
    let made_now = all.iter().find(|c| c.0 != made).expect("a new one");
    assert_eq!(bodies(&w, &made_now.0), ["hello"]);
    assert_eq!(bodies(&w, &made).len(), 0);
}

#[test]
fn a_refused_recipient_makes_no_conversation_and_the_others_still_get_the_message() {
    let w = world();
    let (ann, bob) = (other(), other());
    let me = w.owner.id.canonical();
    let list = format!(
        "not a link\n{me}\nperson:{ann}\nrobot:urn:uuid:01927f00-0000-7000-8000-0000000000a1\n{bob}"
    );
    let answer = send_many(&w, &list, "hello").unwrap();
    let mut lines = answer.lines();
    assert_eq!(lines.next(), Some("message-sent-many-refused"));
    let rows: Vec<&str> = lines.collect();
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert!(rows[0].starts_with("not a link\t"), "{rows:?}");
    assert!(rows[0].ends_with("message.bad-recipient-link"), "{rows:?}");
    assert!(rows[1].starts_with(&format!("person:{me}\t")), "{rows:?}");
    assert!(
        rows[1].ends_with("message.recipient-not-reachable"),
        "{rows:?}"
    );
    // the one conversation per person that was reachable, none for the refused (N1)
    assert_eq!(conversations(&w).len(), 2);
}

#[test]
fn a_bot_seat_is_refused_before_anything_is_read_or_made() {
    let w = world();
    let refused = w.run_as(
        &w.owner,
        Actor::Bot,
        "message.send-many",
        "Message",
        &[("recipients", &other()), ("body", "hi")],
    );
    assert!(refused.is_err());
    assert_eq!(conversations(&w).len(), 0);
}

#[test]
fn the_sender_of_every_message_is_the_caller() {
    let w = world();
    send_many(&w, &format!("{}\n{}", other(), other()), "hello").unwrap();
    for (id, _) in conversations(&w) {
        let thread = rt()
            .block_on(Thread.page(&w.unit, &query(FORM_THREAD, &id)))
            .unwrap();
        assert_eq!(thread.records.len(), 1);
        assert_eq!(
            value(&thread.records[0], "author"),
            w.owner.id.canonical(),
            "N2: the caller's seat"
        );
    }
}

#[test]
fn each_person_is_written_to_once() {
    let w = world();
    let friend = other();
    send_many(&w, &format!("{friend}\nperson:{friend}\n{friend}"), "hello").unwrap();
    let all = conversations(&w);
    assert_eq!(all.len(), 1);
    assert_eq!(bodies(&w, &all[0].0), ["hello"]);
}

#[test]
fn several_existing_pairs_are_all_found_from_one_read_and_a_new_one_is_made_beside_them() {
    let w = world();
    let (ann, bob, cy) = (other(), other(), other());
    let with_ann = w
        .run("conversation.create", "Conversation", &[("with", &ann)])
        .unwrap()
        .record;
    let with_bob = w
        .run("conversation.create", "Conversation", &[("with", &bob)])
        .unwrap()
        .record;
    send_many(&w, &format!("{ann}\n{bob}\n{cy}"), "hello").unwrap();
    let all = conversations(&w);
    assert_eq!(all.len(), 3, "two reused, one made");
    assert_eq!(bodies(&w, &with_ann), ["hello"]);
    assert_eq!(bodies(&w, &with_bob), ["hello"]);
}
