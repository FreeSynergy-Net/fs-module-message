//! `message.unreact`: the caller takes back their own reaction (one emoji) on one message. Only the caller's own reaction goes.
//!
//! Pattern: Command over the host's unit (the twin of `message.react`; the same sight rule and the same refusal for a message the
//! caller does not see).

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{RecordUnit as _, Write, WriteKind};

use super::member::{caller_person, conversation_of_seen_message};
use super::react::emoji_of;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse, unknown};
use crate::kinds::REACTION;

const KEY: &str = "message.unreact";

/// `message.unreact {id, emoji}`.
pub struct MessageUnreact {
    kinds: Kinds,
}

impl MessageUnreact {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageUnreact {
    fn key(&self) -> &str {
        KEY
    }
}

impl Handler<HostUnit> for MessageUnreact {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "emoji"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let emoji = emoji_of(&given)?;
            let actor = caller_person(sent)?;
            let message = unit
                .scoped(&self.kinds.messages)
                .get(id)
                .await?
                .ok_or_else(|| unknown("message", id))?;
            if message.trashed {
                return Err(unknown("message", id));
            }
            conversation_of_seen_message(unit, &message, id, &actor).await?;
            let kind = KindName::parse(REACTION)
                .map_err(|_| refuse("internal", 500, "Reaction is no kind name"))?;
            let held = unit
                .referencing(&kind, "message", id, Trashed::Without)
                .await?;
            let mine: Vec<Write> = held
                .iter()
                .filter(|r| {
                    let f = &r.stored.fields;
                    f.get("actor").is_some_and(|v| v.contains(&actor))
                        && f.get("emoji").is_some_and(|v| v.iter().any(|e| e == emoji))
                })
                .map(|r| Write::on(&r.stored.id, &r.stored.revision, WriteKind::Remove))
                .collect();
            let mut done = Applied::default();
            done.record = id.to_owned();
            if mine.is_empty() {
                "not-reacted".clone_into(&mut done.text);
                return Ok(done);
            }
            unit.scoped(&self.kinds.reactions).write(mine).await?;
            "unreacted".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
