//! The two computed forms of the messages program: the list of conversations (with the last message and the unread count) and the thread
//! of one conversation (the messages in order, each with the reader's own read flag).
//!
//! Pattern: Strategy (two [`PageSource`] objects over the host's reader-bound unit): every record is read through the unit, so a
//! conversation or message the reader does not see is not there, and the read marks that come back are the reader's own (a mark is seen
//! by its reader only). Nothing is stored for the count: it is counted when the page is asked.

use std::collections::BTreeSet;

use async_trait::async_trait;
use fs_kernel_interfaces::module::{Page, PageQuery, RecordView, Refusal, Value};
use fs_kernel_interfaces::object::KindName;
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostRecord, HostUnit, PageSource, Trashed};

use crate::errors::{bad, refuse};
use crate::kinds::{CONVERSATION, MESSAGE, READ_MARK};

/// The form of the list of conversations (the scope is empty).
pub const FORM_CONVERSATIONS: &str = "conversations@1.0.0";
/// The form of one thread (the scope is the conversation).
pub const FORM_THREAD: &str = "thread@1.0.0";

/// The most rows one page holds.
const PAGE_MAX: usize = 100;

/// The list of the conversations the reader is in, the newest activity first.
pub struct ConversationList;
/// The messages of one conversation, the oldest first.
pub struct Thread;

pub(crate) fn kind(object: &str) -> Result<KindName, Refusal> {
    KindName::parse(object).map_err(|_| refuse("internal", 500, "no kind name"))
}

pub(crate) fn field<'a>(record: &'a HostRecord, name: &str) -> Option<&'a str> {
    record
        .stored
        .fields
        .get(name)
        .and_then(|v| v.first())
        .map(String::as_str)
}

fn limit_of(limit: u32) -> usize {
    match limit {
        0 => PAGE_MAX,
        n => (n as usize).min(PAGE_MAX),
    }
}

fn place_of(cursor: &str) -> Result<usize, Refusal> {
    if cursor.is_empty() {
        return Ok(0);
    }
    cursor
        .parse()
        .map_err(|_| bad("the cursor is not one of this module"))
}

/// The ids of the messages the reader has marked read (the host shows a mark to its reader only).
pub(crate) async fn read_by_reader(unit: &HostUnit) -> Result<BTreeSet<String>, Refusal> {
    let marks = kind(READ_MARK)?;
    let mut ids = BTreeSet::new();
    let mut from = None;
    loop {
        let page = unit.list(&marks, from.as_ref(), PAGE_MAX).await?;
        ids.extend(
            page.records
                .iter()
                .filter_map(|m| field(m, "message").map(str::to_owned)),
        );
        match page.next {
            Some(next) => from = Some(next),
            None => return Ok(ids),
        }
    }
}

pub(crate) async fn every(unit: &HostUnit, object: &str) -> Result<Vec<HostRecord>, Refusal> {
    let kind = kind(object)?;
    let mut all = Vec::new();
    let mut from = None;
    loop {
        let page = unit.list(&kind, from.as_ref(), PAGE_MAX).await?;
        all.extend(page.records);
        match page.next {
            Some(next) => from = Some(next),
            None => return Ok(all),
        }
    }
}

pub(crate) fn sent_of(message: &HostRecord) -> &str {
    field(message, "sent").unwrap_or("")
}

pub(crate) fn paged(rows: Vec<RecordView>, q: &PageQuery) -> Result<Page, Refusal> {
    let from = place_of(&q.cursor)?;
    let total = rows.len();
    let mut page = Page::default();
    page.records = rows
        .into_iter()
        .skip(from)
        .take(limit_of(q.limit))
        .collect();
    let end = from.saturating_add(page.records.len());
    if end < total {
        page.next = end.to_string();
    }
    page.total = u64::try_from(total).ok();
    Ok(page)
}

#[async_trait(?Send)]
impl PageSource for ConversationList {
    fn form(&self) -> &str {
        FORM_CONVERSATIONS
    }

    async fn page(&self, unit: &HostUnit, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() {
            return Err(refuse(
                "unknown-scope",
                404,
                "the list of conversations has no scope",
            ));
        }
        let read = read_by_reader(unit).await?;
        let messages = every(unit, MESSAGE).await?;
        let mut rows: Vec<(String, RecordView)> = Vec::new();
        for conversation in every(unit, CONVERSATION).await? {
            let id = conversation.stored.id.clone();
            let mine: Vec<&HostRecord> = messages
                .iter()
                .filter(|m| field(m, "context") == Some(id.as_str()))
                .collect();
            let last = mine.iter().max_by_key(|m| sent_of(m));
            let unread = mine.iter().filter(|m| !read.contains(&m.stored.id)).count();
            let mut view = RecordView::default();
            view.id.clone_from(&id);
            view.values = vec![
                Value::new("id", &id),
                Value::new("title", field(&conversation, "title").unwrap_or("")),
                Value::new("lastSent", last.map_or("", |m| sent_of(m))),
                Value::new(
                    "lastBody",
                    last.and_then(|m| field(m, "body")).unwrap_or(""),
                ),
                Value::new("unread", &unread.to_string()),
            ];
            let order = last.map_or(String::new(), |m| sent_of(m).to_owned());
            rows.push((order, view));
        }
        // newest activity first; a conversation with no message sorts last
        rows.sort_by(|a, b| b.0.cmp(&a.0));
        paged(rows.into_iter().map(|(_, v)| v).collect(), q)
    }
}

#[async_trait(?Send)]
impl PageSource for Thread {
    fn form(&self) -> &str {
        FORM_THREAD
    }

    async fn page(&self, unit: &HostUnit, q: &PageQuery) -> Result<Page, Refusal> {
        if q.scope.is_empty() {
            return Err(bad("the thread needs the conversation as its scope"));
        }
        let read = read_by_reader(unit).await?;
        let mut messages = unit
            .referencing(&kind(MESSAGE)?, "context", &q.scope, Trashed::Without)
            .await?;
        messages.sort_by(|a, b| sent_of(a).cmp(sent_of(b)));
        let rows = messages
            .iter()
            .map(|m| {
                let mut view = RecordView::default();
                view.id.clone_from(&m.stored.id);
                view.values = vec![
                    Value::new("id", &m.stored.id),
                    Value::new("author", field(m, "author").unwrap_or("")),
                    Value::new("body", field(m, "body").unwrap_or("")),
                    Value::new("sent", sent_of(m)),
                    Value::new(
                        "read",
                        if read.contains(&m.stored.id) {
                            "true"
                        } else {
                            "false"
                        },
                    ),
                ];
                view
            })
            .collect();
        paged(rows, q)
    }
}
