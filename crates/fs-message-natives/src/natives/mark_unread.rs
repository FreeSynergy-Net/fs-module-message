//! `message.mark-unread`: the caller wants a message to count as unread again. Every `ReadMark` of the caller on that message is removed;
//! asking when there is none changes nothing.
//!
//! Pattern: Command over the host's unit. The message is read through the host first, so a message the caller does not see is as good as
//! not there (the same refusal as an unknown id). Only the caller's own marks are touched: the host shows a reader their own marks only
//! (the sheet's `sees`), and the reader field is checked again here.

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{RecordUnit as _, Write, WriteKind};

use super::member::{caller_person, conversation_of_seen_message};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse, unknown};
use crate::kinds::READ_MARK;

const KEY: &str = "message.mark-unread";

/// `message.mark-unread {id}`.
pub struct MarkUnread {
    kinds: Kinds,
}

impl MarkUnread {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MarkUnread {
    fn key(&self) -> &str {
        KEY
    }
}

impl Handler<HostUnit> for MarkUnread {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let reader = caller_person(sent)?;
            let message = unit
                .scoped(&self.kinds.messages)
                .get(id)
                .await?
                .ok_or_else(|| unknown("message", id))?;
            if message.trashed {
                return Err(unknown("message", id));
            }
            conversation_of_seen_message(unit, &self.kinds, &message, id, &reader).await?;
            let mark = KindName::parse(READ_MARK)
                .map_err(|_| refuse("internal", 500, "ReadMark is no kind name"))?;
            let marks = unit
                .referencing(&mark, "message", id, Trashed::Without)
                .await?;
            let mine: Vec<Write> = marks
                .iter()
                .filter(|m| {
                    m.stored
                        .fields
                        .get("reader")
                        .is_some_and(|v| v.contains(&reader))
                })
                .map(|m| Write::on(&m.stored.id, &m.stored.revision, WriteKind::Remove))
                .collect();
            let mut done = Applied::default();
            done.record = id.to_owned();
            if mine.is_empty() {
                "already-unread".clone_into(&mut done.text);
                return Ok(done);
            }
            unit.scoped(&self.kinds.read_marks).write(mine).await?;
            "unread".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
