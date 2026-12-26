//! `message.edit {id, body}`: the author changes the body of their own message.
//!
//! Pattern: Command over the host's unit. Only the author may edit: any other person, a person who does not see the message, and a
//! message that is not there all get the same refusal as an unknown id, so no word answers "it is not yours" about a message the caller
//! may not see. The edit writes the new body and the time of the edit (`editedAt`), so a reader sees that it was edited. A body is
//! checked as `message.send` checks it. Today every participant is a person of this installation, so a message has no recipient
//! outside it; when remote recipients exist, the edit must be refused once one of them has the message (card 4 of the CHECKLIST).

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use super::member::{caller_person, conversation_of_seen_message};
use super::message_send::MAX_BODY;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, time_text, unknown};

const KEY: &str = "message.edit";

/// `message.edit {id, body}`.
pub struct MessageEdit {
    kinds: Kinds,
}

impl MessageEdit {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageEdit {
    fn key(&self) -> &str {
        KEY
    }
}

impl Handler<HostUnit> for MessageEdit {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "body"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            // ORDER: these checks look at the ARGUMENTS only. Anything that depends on the message (its author, its conversation, its
            // trash state) comes AFTER the sight check below, so a refusal can never tell a caller about a message they may not see.
            let body = given.one("body").ok_or_else(|| bad("`body` is needed"))?;
            if body.trim().is_empty() {
                return Err(bad("`body` is empty"));
            }
            if body.chars().count() > MAX_BODY {
                return Err(bad(format!("`body` is longer than {MAX_BODY} characters")));
            }
            let me = caller_person(sent)?;
            let message = unit
                .scoped(&self.kinds.messages)
                .get(id)
                .await?
                .ok_or_else(|| unknown("message", id))?;
            if message.trashed {
                return Err(unknown("message", id));
            }
            // not seen, or seen and not the author's: the same answer as an id that is not there
            conversation_of_seen_message(unit, &message, id, &me).await?;
            if !message
                .fields
                .get("author")
                .is_some_and(|v| v.contains(&me))
            {
                return Err(unknown("message", id));
            }
            let mut edit = Fields::new();
            edit.insert("body".into(), vec![body.to_owned()]);
            edit.insert("editedAt".into(), vec![time_text(sent.at())?]);
            unit.scoped(&self.kinds.messages)
                .write(vec![Write::on(
                    &message.id,
                    &message.revision,
                    WriteKind::Update(edit),
                )])
                .await?;
            let mut done = Applied::default();
            id.clone_into(&mut done.record);
            "message-edited".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
