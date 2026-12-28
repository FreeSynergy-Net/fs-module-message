//! The search form on a real host: a case-blind match over the messages the reader sees, the newest first, with the reader's own read
//! flag; no text, or a text that is too long, is refused.

mod common;

use common::chat::{other, query, value};
use common::{rt, world};
use fs_messages_natives::{FORM_SEARCH, Search};
use fs_object_host::PageSource as _;

fn talk(w: &common::World) -> String {
    w.run(
        "conversation.create",
        "Conversation",
        &[("with", &other()), ("title", "plans")],
    )
    .expect("the conversation is made")
    .record
}

fn send(w: &common::World, conversation: &str, body: &str) -> String {
    w.run(
        "message.send",
        "Message",
        &[("conversation", conversation), ("body", body)],
    )
    .expect("the message goes out")
    .record
}

#[test]
fn the_search_finds_the_messages_with_the_text_case_blind_newest_first_and_flags_the_read_ones() {
    let w = world();
    let c = talk(&w);
    let first = send(&w, &c, "Lunch at noon");
    send(&w, &c, "bring the maps");
    let third = send(&w, &c, "no lunch today");
    w.run("message.mark-read", "Message", &[("id", &first)])
        .expect("marked");
    let page = rt()
        .block_on(Search.page(&w.unit, &query(FORM_SEARCH, "LUNCH")))
        .expect("the page");
    let bodies: Vec<&str> = page.records.iter().map(|r| value(r, "body")).collect();
    assert_eq!(bodies, ["no lunch today", "Lunch at noon"]);
    assert_eq!(page.records[0].id, third);
    assert_eq!(value(&page.records[0], "read"), "false");
    assert_eq!(value(&page.records[1], "read"), "true");
    assert_eq!(value(&page.records[0], "conversation"), c);
}

#[test]
fn a_text_nobody_wrote_finds_nothing() {
    let w = world();
    let c = talk(&w);
    send(&w, &c, "hello");
    let page = rt()
        .block_on(Search.page(&w.unit, &query(FORM_SEARCH, "zebra")))
        .expect("the page");
    assert_eq!(page.records.len(), 0);
}

#[test]
fn no_text_and_a_text_too_long_are_refused() {
    let w = world();
    for scope in [String::new(), "   ".to_owned(), "x".repeat(201)] {
        assert!(
            rt().block_on(Search.page(&w.unit, &query(FORM_SEARCH, &scope)))
                .is_err(),
            "scope {scope:?} must be refused"
        );
    }
}
