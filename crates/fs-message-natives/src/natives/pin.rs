//! `message.pin` and `message.unpin`: a person of the conversation pins one message to the conversation, or takes the pin away. One `Pin`
//! per message (whoever asks first holds it); a conversation holds at most [`MOST_PINS`] pins.
//!
//! Pattern: Command over the host's unit. The pin is seen by the participants of the conversation (the sheet's `sees`, from the `context`
//! copy); a message the caller does not see is as good as not there (the refusal of an unknown id).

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
use crate::kinds::PIN;

/// The most pins one conversation holds: a pinboard is a short list of what matters, never the whole talk.
pub const MOST_PINS: usize = 50;

const KEY_PIN: &str = "message.pin";
const KEY_UNPIN: &str = "message.unpin";

fn pin_kind() -> Result<KindName, Refusal> {
    KindName::parse(PIN).map_err(|_| refuse("internal", 500, "Pin is no kind name"))
}

/// `message.pin {id}`.
pub struct MessagePin {
    kinds: Kinds,
}

impl MessagePin {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessagePin {
    fn key(&self) -> &str {
        KEY_PIN
    }
}

impl Handler<HostUnit> for MessagePin {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let actor = caller_person(sent)?;
            let conversation = conversation_of(unit, &self.kinds, id, &actor).await?;
            let kind = pin_kind()?;
            let mut done = Applied::default();
            done.record = id.to_owned();
            let held = unit
                .referencing(&kind, "message", id, Trashed::Without)
                .await?;
            if !held.is_empty() {
                "already-pinned".clone_into(&mut done.text);
                return Ok(done);
            }
            let pinned = unit
                .referencing(&kind, "context", &conversation, Trashed::Without)
                .await?;
            if pinned.len() >= MOST_PINS {
                return Err(refuse(
                    "limit",
                    409,
                    format!("a conversation holds at most {MOST_PINS} pins; unpin one first"),
                ));
            }
            let mut fields = Fields::new();
            fields.insert("message".into(), vec![id.to_owned()]);
            fields.insert("context".into(), vec![conversation]);
            fields.insert("pinnedBy".into(), vec![actor]);
            unit.scoped(&self.kinds.pins)
                .write(vec![Write::create(fields)])
                .await?;
            "pinned".clone_into(&mut done.text);
            Ok(done)
        })
    }
}

/// `message.unpin {id}`: any person who sees the message takes its pin away.
pub struct MessageUnpin {
    kinds: Kinds,
}

impl MessageUnpin {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageUnpin {
    fn key(&self) -> &str {
        KEY_UNPIN
    }
}

impl Handler<HostUnit> for MessageUnpin {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let actor = caller_person(sent)?;
            conversation_of(unit, &self.kinds, id, &actor).await?;
            let held = unit
                .referencing(&pin_kind()?, "message", id, Trashed::Without)
                .await?;
            let mut done = Applied::default();
            done.record = id.to_owned();
            if held.is_empty() {
                "not-pinned".clone_into(&mut done.text);
                return Ok(done);
            }
            let gone: Vec<Write> = held
                .iter()
                .map(|p| Write::on(&p.stored.id, &p.stored.revision, WriteKind::Remove))
                .collect();
            unit.scoped(&self.kinds.pins).write(gone).await?;
            "unpinned".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
