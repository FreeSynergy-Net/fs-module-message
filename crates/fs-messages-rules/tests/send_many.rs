//! `message.send-many`: the order of work and the answer. Pattern: Conformance kit with a fake `Delivery` (the native's real port is the
//! store; the rows here pin the rules of the contract: one person once, a refusal never stops the others, one row per refused recipient).

#![allow(clippy::unused_async_trait_impl)]

use fs_messages_rules::{Delivery, Item, Recipient, Recipients, Refusal, Row, send_many};

/// Records what was delivered; refuses the recipients named in `refuse`.
#[derive(Default)]
struct Fake {
    sent: Vec<(String, String)>,
    refuse: Vec<(&'static str, Refusal)>,
}

impl Delivery for Fake {
    async fn deliver(&mut self, to: &Recipient, body: &str) -> Result<(), Refusal> {
        if let Some((_, why)) = self.refuse.iter().find(|(r, _)| *r == to.as_link()) {
            return Err(*why);
        }
        self.sent.push((to.as_link(), body.to_owned()));
        Ok(())
    }
}

/// The limit the shipped data of the module names (`data/limits.toml`); the rules crate holds no number of its own.
const MAX_RECIPIENTS: usize = 100;

fn parse_list(list: &str) -> Result<Recipients, Refusal> {
    Recipients::parse(list, MAX_RECIPIENTS)
}

const A: &str = "person:urn:uuid:01927f00-0000-7000-8000-0000000000a1";
const B: &str = "person:urn:uuid:01927f00-0000-7000-8000-0000000000b2";
const C: &str = "person:urn:uuid:01927f00-0000-7000-8000-0000000000c3";

fn list(lines: &[&str]) -> Recipients {
    parse_list(&lines.join("\n")).unwrap()
}

#[tokio::test]
async fn all_go_out_and_the_answer_is_empty() {
    let mut d = Fake::default();
    let rows = send_many(&mut d, &list(&[A, B, C]), "The meeting is cancelled.")
        .await
        .unwrap();
    assert_eq!(rows, []);
    let to: Vec<&str> = d.sent.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(to, [A, B, C]);
    assert!(d.sent.iter().all(|(_, b)| b == "The meeting is cancelled."));
}

#[tokio::test]
async fn a_refused_recipient_in_the_middle_does_not_stop_the_next() {
    let mut d = Fake {
        refuse: vec![(B, Refusal::NOT_REACHABLE)],
        ..Fake::default()
    };
    let rows = send_many(&mut d, &list(&[A, B, C]), "x").await.unwrap();
    assert_eq!(
        rows,
        [Row {
            recipient: B.into(),
            reason: Refusal::NOT_REACHABLE
        }]
    );
    let to: Vec<&str> = d.sent.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(to, [A, C], "the one after the refused still got it");
}

#[tokio::test]
async fn the_same_person_twice_is_sent_once_even_with_another_case_of_the_kind() {
    let upper = A.to_uppercase().replacen("PERSON", "person", 1);
    let mut d = Fake::default();
    send_many(&mut d, &list(&[A, B, &upper, A]), "x")
        .await
        .unwrap();
    let to: Vec<&str> = d.sent.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(to, [A, B]);
}

#[test]
fn an_empty_list_is_refused_and_blank_lines_do_not_count() {
    assert_eq!(parse_list(""), Err(Refusal::NO_RECIPIENTS));
    assert_eq!(parse_list("\n  \n\t\n"), Err(Refusal::NO_RECIPIENTS));
}

#[tokio::test]
async fn a_line_that_is_no_link_becomes_a_row_and_the_good_ones_still_go_out() {
    let mut d = Fake::default();
    let r = parse_list(&format!("{A}\nnot a link\n{B}\nmissing-colon\nurn:\n:id")).unwrap();
    let rows = send_many(&mut d, &r, "x").await.unwrap();
    let bad: Vec<&str> = rows.iter().map(|r| r.recipient.as_str()).collect();
    assert_eq!(bad, ["not a link", "missing-colon", "urn:", ":id"]);
    assert!(rows.iter().all(|r| r.reason == Refusal::BAD_LINK));
    let to: Vec<&str> = d.sent.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(to, [A, B]);
    assert_eq!(r.items().len(), 6);
    assert!(matches!(r.items()[1], Item::Bad(_)));
}

#[tokio::test]
async fn an_empty_body_sends_nothing_to_anyone() {
    let mut d = Fake::default();
    let e = send_many(&mut d, &list(&[A, B]), "  \n ").await;
    assert_eq!(e, Err(Refusal::NO_BODY));
    assert_eq!(d.sent.len(), 0);
}

#[tokio::test]
async fn every_refusal_is_the_one_uniform_reason_so_the_answer_does_not_leak() {
    let mut d = Fake {
        refuse: vec![
            (A, Refusal::NOT_REACHABLE),
            (B, Refusal::NOT_IN_THE_CONVERSATION),
            (C, Refusal::NOT_SEEN),
        ],
        ..Fake::default()
    };
    let rows = send_many(&mut d, &list(&[A, B, C]), "x").await.unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].recipient, A);
    assert!(
        rows.iter().all(|r| r.reason == Refusal::NOT_REACHABLE),
        "{rows:?}"
    );
    assert_eq!(d.sent.len(), 0);
}

#[test]
fn more_lines_than_the_bound_are_refused_before_anything_is_sent() {
    let many: Vec<String> = (0..=MAX_RECIPIENTS)
        .map(|n| format!("person:urn:uuid:01927f00-0000-7000-8000-{n:012x}"))
        .collect();
    assert_eq!(
        parse_list(&many.join("\n")),
        Err(Refusal::TOO_MANY_RECIPIENTS)
    );
    let ok = &many[..MAX_RECIPIENTS];
    assert_eq!(
        parse_list(&ok.join("\n\n")).unwrap().items().len(),
        MAX_RECIPIENTS
    );
}

#[tokio::test]
async fn a_line_copied_from_event_get_is_accepted_with_its_roles_ignored_and_a_bare_reference_is_a_person()
 {
    let from_event = format!("{A} [organizer, guest]");
    let bare = A.trim_start_matches("person:");
    let mut d = Fake::default();
    let r = parse_list(&format!("{from_event}\n{bare}\n{B}")).unwrap();
    let rows = send_many(&mut d, &r, "x").await.unwrap();
    assert_eq!(
        rows,
        [],
        "roles are ignored; the bare reference is the same person as the first line"
    );
    let to: Vec<&str> = d.sent.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(to, [A, B]);
}

#[test]
fn a_bad_reference_is_not_a_link_and_an_unknown_art_word_is_no_art() {
    let r = parse_list("person:no reference here\nperson:").unwrap();
    assert!(
        r.items().iter().all(|i| matches!(i, Item::Bad(_))),
        "{:?}",
        r.items()
    );
    // `robot:` is no art word: the whole token is read as a reference (an IRI), so the person is the one the IRI names; the delivery decides
    let r = parse_list("robot:urn:uuid:01927f00-0000-7000-8000-0000000000a1").unwrap();
    let Item::Link(l) = &r.items()[0] else {
        panic!("a link")
    };
    assert_eq!(
        (l.art(), l.reference()),
        (
            "person",
            "robot:urn:uuid:01927f00-0000-7000-8000-0000000000a1"
        )
    );
}

#[test]
fn a_group_an_organization_or_a_profile_line_is_no_recipient() {
    let u = "urn:uuid:01927f00-0000-7000-8000-0000000000a1";
    let r = parse_list(&format!(
        "group:{u}\norganization:{u}\nprofile:{u}\nGROUP:{u} [admin]"
    ))
    .unwrap();
    assert_eq!(r.items().len(), 4);
    assert!(
        r.items().iter().all(|i| matches!(i, Item::Bad(_))),
        "{:?}",
        r.items()
    );
}

#[test]
fn a_bad_line_is_echoed_at_a_bounded_length() {
    let long = "x".repeat(5000);
    let r = parse_list(&long).unwrap();
    let Item::Bad(echo) = &r.items()[0] else {
        panic!("a bad line")
    };
    assert_eq!(echo.chars().count(), 200);
}

#[tokio::test]
async fn the_callers_own_block_is_said_plainly_and_any_other_reason_stays_the_uniform_one() {
    let mut d = Fake {
        refuse: vec![(A, Refusal::YOU_BLOCKED), (B, Refusal::NOT_SEEN)],
        ..Fake::default()
    };
    let rows = send_many(&mut d, &list(&[A, B, C]), "x").await.unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].reason, Refusal::YOU_BLOCKED);
    assert_eq!(
        rows[1].reason,
        Refusal::NOT_REACHABLE,
        "a reason that is not safe to show is the uniform one"
    );
}
