//! `draft.create` and `draft.send` on a real host: an AI seat drafts for the person who started it, only that person sends it, the sent
//! message is the person's own and marked as written by an AI, a draft that changed is not sent, and a draft is sent once.

mod common;

use common::chat::{bodies, other};
use common::{World, person, world, world_policed};
use fs_kernel_types::BasicValue as _;
use fs_objects::ObjectId;

fn talk(w: &World) -> String {
    w.run(
        "conversation.create",
        "Conversation",
        &[("with", &other()), ("title", "plans")],
    )
    .expect("the conversation is made")
    .record
}

fn revision_of(w: &World, draft: &str) -> String {
    w.get(&w.kind("draft"), draft)
        .expect("the draft is there")
        .revision
}

#[test]
fn an_ai_drafts_and_the_person_sends_it_as_their_own_marked_message() {
    let w = world_policed();
    let c = talk(&w);
    let draft = w
        .run_ai(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "see you at noon")],
        )
        .expect("the AI drafts")
        .record;
    assert_eq!(bodies(&w, &c).len(), 0, "a draft is no message");
    let seen = revision_of(&w, &draft);
    let sent = w
        .run("draft.send", "Draft", &[("id", &draft), ("seen", &seen)])
        .expect("the person sends it")
        .record;
    assert_eq!(bodies(&w, &c), ["see you at noon"]);
    let message = w.get(&w.kind("message"), &sent).expect("the message");
    let field = |name: &str| message.fields.get(name).and_then(|v| v.first()).cloned();
    assert_eq!(field("aiMarked").as_deref(), Some("true"), "the AI mark");
    assert_eq!(
        field("author").as_deref(),
        Some(w.owner.id.canonical().as_str()),
        "the person is the author"
    );
    // a draft is sent once
    let again = w.run("draft.send", "Draft", &[("id", &draft), ("seen", &seen)]);
    assert!(
        again.is_err(),
        "the second send of the same draft is refused"
    );
    assert_eq!(bodies(&w, &c).len(), 1);
}

#[test]
fn an_ai_never_sends_a_draft() {
    let w = world_policed();
    let c = talk(&w);
    let draft = w
        .run_ai(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "hello")],
        )
        .expect("the AI drafts")
        .record;
    let seen = revision_of(&w, &draft);
    let refused = w.run_ai("draft.send", "Draft", &[("id", &draft), ("seen", &seen)]);
    assert!(refused.is_err(), "an AI seat may not send");
    assert_eq!(bodies(&w, &c).len(), 0);
}

#[test]
fn a_draft_that_changed_since_the_person_saw_it_is_not_sent() {
    let w = world();
    let c = talk(&w);
    let draft = w
        .run(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "first")],
        )
        .expect("the person drafts")
        .record;
    let refused = w
        .run(
            "draft.send",
            "Draft",
            &[("id", &draft), ("seen", "an-older-revision")],
        )
        .expect_err("a stale revision is refused");
    assert!(
        format!("{:?}", refused.kind()).contains("changed"),
        "{refused:?}"
    );
    assert_eq!(bodies(&w, &c).len(), 0);
}

#[test]
fn a_persons_own_draft_is_sent_without_the_ai_mark() {
    let w = world();
    let c = talk(&w);
    let draft = w
        .run(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "mine")],
        )
        .expect("the person drafts")
        .record;
    let seen = revision_of(&w, &draft);
    let sent = w
        .run("draft.send", "Draft", &[("id", &draft), ("seen", &seen)])
        .expect("sent")
        .record;
    let message = w.get(&w.kind("message"), &sent).expect("the message");
    assert_ne!(
        message
            .fields
            .get("aiMarked")
            .and_then(|v| v.first())
            .map(String::as_str),
        Some("true")
    );
}

#[test]
fn a_draft_for_a_conversation_the_voucher_is_not_in_is_refused() {
    let w = world();
    let c = talk(&w);
    let stranger = person(ObjectId::new());
    let refused = w.run_as(
        &stranger,
        fs_kernel_interfaces::module::Actor::Person,
        "draft.create",
        "Draft",
        &[("conversation", &c), ("body", "sneaky")],
    );
    assert!(
        refused.is_err(),
        "a person outside the conversation cannot draft into it"
    );
}
