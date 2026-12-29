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

#[test]
fn the_person_edits_an_ai_draft_before_sending_and_the_mark_stays() {
    let w = world_policed();
    let c = talk(&w);
    let draft = w
        .run_ai(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "see you at nine")],
        )
        .expect("the AI drafts")
        .record;
    let seen = revision_of(&w, &draft);
    w.run(
        "draft.edit",
        "Draft",
        &[("id", &draft), ("body", "see you at ten"), ("seen", &seen)],
    )
    .expect("the person edits their draft");
    // the edit moved the revision: the old one is no longer the one the person saw
    let stale = w.run("draft.send", "Draft", &[("id", &draft), ("seen", &seen)]);
    assert!(
        stale.is_err(),
        "a send on the revision before the edit is refused"
    );
    let seen = revision_of(&w, &draft);
    let sent = w
        .run("draft.send", "Draft", &[("id", &draft), ("seen", &seen)])
        .expect("sent")
        .record;
    assert_eq!(bodies(&w, &c), ["see you at ten"]);
    let message = w.get(&w.kind("message"), &sent).expect("the message");
    assert_eq!(
        message
            .fields
            .get("aiMarked")
            .and_then(|v| v.first())
            .map(String::as_str),
        Some("true"),
        "an edited AI text stays marked"
    );
}

#[test]
fn an_ai_never_edits_or_deletes_a_draft() {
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
    assert!(
        w.run_ai(
            "draft.edit",
            "Draft",
            &[("id", &draft), ("body", "changed"), ("seen", &seen)]
        )
        .is_err()
    );
    assert!(
        w.run_ai("draft.delete", "Draft", &[("id", &draft)])
            .is_err()
    );
}

#[test]
fn a_deleted_draft_cannot_be_sent() {
    let w = world();
    let c = talk(&w);
    let draft = w
        .run(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "never mind")],
        )
        .expect("the person drafts")
        .record;
    let seen = revision_of(&w, &draft);
    w.run("draft.delete", "Draft", &[("id", &draft)])
        .expect("the person throws it away");
    let refused = w.run("draft.send", "Draft", &[("id", &draft), ("seen", &seen)]);
    assert!(refused.is_err(), "a deleted draft is as good as not there");
    assert_eq!(bodies(&w, &c).len(), 0);
}

#[test]
fn the_drafts_page_lists_the_readers_drafts_with_the_revision_to_name() {
    use common::chat::{query, value};
    use fs_messages_natives::{Drafts, FORM_DRAFTS};
    use fs_object_host::PageSource as _;
    let w = world();
    let c = talk(&w);
    let draft = w
        .run(
            "draft.create",
            "Draft",
            &[("conversation", &c), ("body", "later")],
        )
        .expect("drafted")
        .record;
    let page = common::rt()
        .block_on(Drafts.page(&w.unit, &query(FORM_DRAFTS, "")))
        .expect("the page");
    assert_eq!(page.records.len(), 1);
    let row = &page.records[0];
    assert_eq!(value(row, "body"), "later");
    assert_eq!(value(row, "seen"), revision_of(&w, &draft));
    // a conversation with no draft shows none
    let none = common::rt()
        .block_on(Drafts.page(
            &w.unit,
            &query(FORM_DRAFTS, "urn:uuid:00000000-0000-0000-0000-000000000000"),
        ))
        .expect("the page");
    assert_eq!(none.records.len(), 0);
}
