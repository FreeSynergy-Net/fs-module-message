//! The words a row of `message.send-many` reads the host with: the conversations the owner sees, their messages and their stays.
#![allow(dead_code, clippy::must_use_candidate, clippy::missing_panics_doc)]

use fs_kernel_interfaces::object::KindName;
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_messages_natives::{ConversationList, FORM_CONVERSATIONS, FORM_THREAD, Thread};
use fs_object_host::PageSource as _;
use fs_objects::ObjectId;

use super::{World, person, rt};

pub fn other() -> String {
    person(ObjectId::new()).id.canonical()
}

pub fn query(form: &str, scope: &str) -> fs_kernel_interfaces::module::PageQuery {
    let mut q = fs_kernel_interfaces::module::PageQuery::default();
    form.clone_into(&mut q.form);
    scope.clone_into(&mut q.scope);
    q
}

pub fn value<'a>(row: &'a fs_kernel_interfaces::module::RecordView, name: &str) -> &'a str {
    row.values
        .iter()
        .find(|v| v.path == name)
        .map_or("", |v| v.text.as_str())
}

/// The conversations the owner sees: (id, title).
pub fn conversations(w: &World) -> Vec<(String, String)> {
    rt().block_on(ConversationList.page(&w.unit, &query(FORM_CONVERSATIONS, "")))
        .unwrap()
        .records
        .iter()
        .map(|r| (r.id.clone(), value(r, "title").to_owned()))
        .collect()
}

pub fn bodies(w: &World, conversation: &str) -> Vec<String> {
    rt().block_on(Thread.page(&w.unit, &query(FORM_THREAD, conversation)))
        .unwrap()
        .records
        .iter()
        .map(|r| value(r, "body").to_owned())
        .collect()
}

pub fn stays_of(w: &World, conversation: &str) -> Vec<(String, bool)> {
    let all = rt()
        .block_on(w.unit.referencing(
            &KindName::parse("Membership").unwrap(),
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

pub fn send_many(w: &World, list: &str, body: &str) -> Result<String, String> {
    w.run(
        "message.send-many",
        "Message",
        &[("recipients", list), ("body", body)],
    )
    .map(|a| a.text)
    .map_err(|why| format!("{why:?}"))
}
