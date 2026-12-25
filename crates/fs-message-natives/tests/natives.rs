//! The words of the message module on a real host: the first proof of the smallest slice (a conversation, a message, a read mark).

mod common;

use common::{World, person, world};
use fs_kernel_interfaces::module::Actor;
use fs_kernel_types::BasicValue as _;
use fs_objects::ObjectId;

fn other() -> String {
    person(ObjectId::new()).id.canonical()
}

#[test]
fn a_conversation_and_a_message_in_it_and_a_read_mark() {
    let w: World = world();
    let friend = other();
    let made = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &friend), ("title", "plans")],
        )
        .expect("the conversation is made");
    let conversation = made.record.clone();
    assert_ne!(conversation, String::new());
    let record = w
        .get(&w.kind("conversations"), &conversation)
        .expect("it is there");
    assert_eq!(
        record.fields.get("title").unwrap(),
        &vec!["plans".to_owned()]
    );

    let sent = w
        .run(
            "message.send",
            "Message",
            &[("conversation", &conversation), ("body", "hello")],
        )
        .expect("the message goes out");
    let message = w
        .get(&w.kind("messages"), &sent.record)
        .expect("the message");
    assert_eq!(
        message.fields.get("body").unwrap(),
        &vec!["hello".to_owned()]
    );
    assert_eq!(
        message.fields.get("context").unwrap(),
        &vec![conversation.clone()]
    );

    let first = w
        .run("message.mark-read", "Message", &[("id", &sent.record)])
        .unwrap();
    assert_eq!(first.text, "read");
    let again = w
        .run("message.mark-read", "Message", &[("id", &sent.record)])
        .unwrap();
    assert_eq!(again.text, "already-read");
}

#[test]
fn a_bot_seat_may_not_ask_the_words() {
    let w = world();
    let refused = w.run_as(
        &w.owner,
        Actor::Bot,
        "conversation.create",
        "Conversation",
        &[("with", &other())],
    );
    assert!(refused.is_err());
}

#[test]
fn a_message_into_a_conversation_that_is_not_there_is_refused() {
    let w = world();
    let refused = w.run(
        "message.send",
        "Message",
        &[
            ("conversation", &ObjectId::new().to_string()),
            ("body", "lost"),
        ],
    );
    assert!(refused.is_err());
}

fn query(form: &str, scope: &str) -> fs_kernel_interfaces::module::PageQuery {
    let mut q = fs_kernel_interfaces::module::PageQuery::default();
    form.clone_into(&mut q.form);
    scope.clone_into(&mut q.scope);
    q
}

fn value<'a>(row: &'a fs_kernel_interfaces::module::RecordView, name: &str) -> &'a str {
    row.values
        .iter()
        .find(|v| v.path == name)
        .map_or("", |v| v.text.as_str())
}

#[test]
fn the_list_shows_the_last_message_and_the_unread_count_and_the_thread_the_read_flags() {
    use fs_message_natives::{ConversationList, FORM_CONVERSATIONS, FORM_THREAD, Thread};
    use fs_object_host::PageSource as _;
    let w = world();
    let made = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &other()), ("title", "plans")],
        )
        .unwrap();
    let c = made.record;
    let first = w
        .run(
            "message.send",
            "Message",
            &[("conversation", &c), ("body", "one")],
        )
        .unwrap()
        .record;
    let second = w
        .run(
            "message.send",
            "Message",
            &[("conversation", &c), ("body", "two")],
        )
        .unwrap()
        .record;
    w.run("message.mark-read", "Message", &[("id", &first)])
        .unwrap();

    let list = common::rt()
        .block_on(ConversationList.page(&w.unit, &query(FORM_CONVERSATIONS, "")))
        .unwrap();
    assert_eq!(list.records.len(), 1);
    let row = &list.records[0];
    assert_eq!(value(row, "title"), "plans");
    assert_eq!(value(row, "lastBody"), "two");
    assert_eq!(value(row, "unread"), "1");

    let thread = common::rt()
        .block_on(Thread.page(&w.unit, &query(FORM_THREAD, &c)))
        .unwrap();
    let bodies: Vec<&str> = thread.records.iter().map(|r| value(r, "body")).collect();
    assert_eq!(bodies, ["one", "two"]);
    assert_eq!(value(&thread.records[0], "read"), "true");
    assert_eq!(value(&thread.records[1], "read"), "false");
    assert_eq!(thread.records[1].id, second);
}

#[test]
fn a_message_of_a_conversation_the_caller_is_not_in_cannot_be_marked_read() {
    let w: World = world();
    let made = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &other()), ("title", "plans")],
        )
        .expect("the conversation is made");
    let sent = w
        .run(
            "message.send",
            "Message",
            &[("conversation", &made.record), ("body", "hello")],
        )
        .expect("the message goes out");
    let stranger = person(ObjectId::new());
    let refused = w
        .run_as(
            &stranger,
            Actor::Person,
            "message.mark-read",
            "Message",
            &[("id", &sent.record)],
        )
        .unwrap_err();
    assert!(
        format!("{refused:?}").contains("unknown-record"),
        "{refused:?}"
    );
}

#[test]
fn an_untitled_talk_with_the_same_person_is_reused_and_a_titled_one_is_new() {
    let w: World = world();
    let friend = other();
    let first = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .expect("the talk is made");
    assert_eq!(first.text, "conversation-created");
    let again = w
        .run("conversation.create", "Conversation", &[("with", &friend)])
        .expect("the talk is found");
    assert_eq!(again.text, "conversation-reused");
    assert_eq!(again.record, first.record);
    // the same pair the sending words find: send-many into this person lands in the same conversation
    let titled = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &friend), ("title", "plans")],
        )
        .expect("a titled talk is always new");
    assert_eq!(titled.text, "conversation-created");
    assert_ne!(titled.record, first.record);
    // another person: a new talk
    let other_friend = other();
    let second = w
        .run(
            "conversation.create",
            "Conversation",
            &[("with", &other_friend)],
        )
        .expect("a second talk");
    assert_eq!(second.text, "conversation-created");
    assert_ne!(second.record, first.record);
}
