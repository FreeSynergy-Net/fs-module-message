//! `message.mark-read`: the caller has read one message. One `ReadMark` per (message, reader); asking again changes nothing.
//!
//! Pattern: Command over the host's unit. The message is read through the host, so a message the caller does not see is as good as not
//! there (the same refusal as an unknown id). The mark is seen by its reader only (the sheet's `sees`).

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{Fields, RecordUnit as _, Write};

use super::member::{caller_person, conversation_of_seen_message};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse, unknown};
use crate::kinds::READ_MARK;

const KEY: &str = "message.mark-read";

/// `message.mark-read {id}`.
pub struct MarkRead {
    kinds: Kinds,
}

impl MarkRead {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MarkRead {
    fn key(&self) -> &str {
        KEY
    }
}

impl Handler<HostUnit> for MarkRead {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let reader = caller_person(sent)?;
            // the host reads under the sight rule: a message of a conversation the caller is not in is not there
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
            let mut done = Applied::default();
            done.record = id.to_owned();
            if marks.iter().any(|m| {
                m.stored
                    .fields
                    .get("reader")
                    .is_some_and(|v| v.contains(&reader))
            }) {
                "already-read".clone_into(&mut done.text);
                return Ok(done);
            }
            let mut fields = Fields::new();
            fields.insert("message".into(), vec![id.to_owned()]);
            fields.insert("reader".into(), vec![reader]);
            unit.scoped(&self.kinds.read_marks)
                .write(vec![Write::create(fields)])
                .await?;
            "read".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
