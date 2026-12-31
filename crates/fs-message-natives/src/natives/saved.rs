//! `message.save` and `message.unsave`: the caller keeps one message for themself (a bookmark), or lets it go. One `SavedMessage` per
//! (message, person); asking again changes nothing. Only the person who saved it sees it (the sheet's `sees = by self`).
//!
//! Pattern: Command over the host's unit. A message the caller does not see is as good as not there (the refusal of an unknown id).

use fs_kernel_interfaces::module::{Applied, Refusal};
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use super::member::caller_person;
use super::seen::conversation_of;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse};
use crate::kinds::SAVED;

const KEY_SAVE: &str = "message.save";
const KEY_UNSAVE: &str = "message.unsave";

fn saved_kind() -> Result<KindName, Refusal> {
    KindName::parse(SAVED).map_err(|_| refuse("internal", 500, "SavedMessage is no kind name"))
}

/// `message.save {id}`.
pub struct MessageSave {
    kinds: Kinds,
}

impl MessageSave {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageSave {
    fn key(&self) -> &str {
        KEY_SAVE
    }
}

impl Handler<HostUnit> for MessageSave {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let person = caller_person(sent)?;
            conversation_of(unit, &self.kinds, id, &person).await?;
            let held = unit
                .referencing(&saved_kind()?, "message", id, Trashed::Without)
                .await?;
            let mut done = Applied::default();
            done.record = id.to_owned();
            if held.iter().any(|s| {
                s.stored
                    .fields
                    .get("person")
                    .is_some_and(|v| v.contains(&person))
            }) {
                "already-saved".clone_into(&mut done.text);
                return Ok(done);
            }
            let mut fields = Fields::new();
            fields.insert("message".into(), vec![id.to_owned()]);
            fields.insert("person".into(), vec![person]);
            unit.scoped(&self.kinds.saved)
                .write(vec![Write::create(fields)])
                .await?;
            "saved".clone_into(&mut done.text);
            Ok(done)
        })
    }
}

/// `message.unsave {id}`: only the caller's own bookmark goes.
pub struct MessageUnsave {
    kinds: Kinds,
}

impl MessageUnsave {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageUnsave {
    fn key(&self) -> &str {
        KEY_UNSAVE
    }
}

impl Handler<HostUnit> for MessageUnsave {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let person = caller_person(sent)?;
            conversation_of(unit, &self.kinds, id, &person).await?;
            let held = unit
                .referencing(&saved_kind()?, "message", id, Trashed::Without)
                .await?;
            let mine: Vec<Write> = held
                .iter()
                .filter(|s| {
                    s.stored
                        .fields
                        .get("person")
                        .is_some_and(|v| v.contains(&person))
                })
                .map(|s| Write::on(&s.stored.id, &s.stored.revision, WriteKind::Remove))
                .collect();
            let mut done = Applied::default();
            done.record = id.to_owned();
            if mine.is_empty() {
                "not-saved".clone_into(&mut done.text);
                return Ok(done);
            }
            unit.scoped(&self.kinds.saved).write(mine).await?;
            "unsaved".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
