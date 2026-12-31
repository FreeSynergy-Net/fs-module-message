//! `message.send`: one message into a conversation the caller is in. The ONE record is the delivery to every participant: there is no
//! copy per person, and the sight rule of the sheet (memberships) is what shows it to them.
//!
//! Pattern: Command over the host's unit (Template method: the caller is a person, the caller is a participant, the reply points at a
//! message of the same conversation, then one write). The author is the caller, never an argument.

use fs_kernel_interfaces::module::{Applied, Refusal};
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write};

use super::member::{caller_person, is_member};
use super::mentions;
use super::stays::open_stays;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, time_text, unknown};
use crate::guard::Guard;
use crate::limits::{Budget, rate_exceeded};

const KEY: &str = "message.send";
/// The longest body of one message, in characters.
pub const MAX_BODY: usize = 20_000;

/// `message.send {conversation, body, inReplyTo?, mentions?}`.
pub struct MessageSend {
    kinds: Kinds,
    budget: Budget,
    guard: Guard,
}

impl MessageSend {
    /// The word over the kinds of the sheet, counting every message against `budget` (the budget `message.send-many` shares); a send into
    /// a talk between two people asks `guard` first, so a block that came after the talk began still stops it.
    #[must_use]
    pub fn over(kinds: Kinds, budget: Budget, guard: Guard) -> Self {
        Self {
            kinds,
            budget,
            guard,
        }
    }
}

impl Keyed for MessageSend {
    fn key(&self) -> &str {
        KEY
    }
}

/// The ONE write of a message: the author is `author`, the delivery is the one record. The caller has checked the stay, the reply and the
/// body. Shared by `message.send` and `message.send-many`, so both write a message the same way.
pub(super) async fn write_message(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    author: &str,
    body: &str,
    reply_to: Option<&str>,
    now: &str,
) -> Result<String, Refusal> {
    write_message_with(
        unit,
        kinds,
        conversation,
        author,
        body,
        reply_to,
        now,
        Fields::new(),
    )
    .await
}

/// [`write_message`] with `extra` fields of the new record (the forward word adds where the message came from).
#[allow(clippy::too_many_arguments)]
pub(super) async fn write_message_with(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    author: &str,
    body: &str,
    reply_to: Option<&str>,
    now: &str,
    extra: Fields,
) -> Result<String, Refusal> {
    let mut fields = extra;
    fields.insert("context".into(), vec![conversation.to_owned()]);
    if let Some(reply_to) = reply_to {
        fields.insert("inReplyTo".into(), vec![reply_to.to_owned()]);
    }
    fields.insert("author".into(), vec![author.to_owned()]);
    fields.insert("body".into(), vec![body.to_owned()]);
    fields
        .entry("bodyMediaType".into())
        .or_insert_with(|| vec!["plain".into()]);
    fields.insert("sent".into(), vec![now.to_owned()]);
    fields.insert("delivery".into(), vec!["sent".into()]);
    fields.insert("encryption".into(), vec!["none".into()]);
    let made = unit
        .scoped(&kinds.messages)
        .write(vec![Write::create(fields)])
        .await?;
    Ok(made.object)
}

/// What stands between a caller who is in `conversation` and a new message there: the guard of the pairs for a talk of two (a block that
/// came after the talk began still stops it) and one place of the send budget. Shared by `message.send` and `message.forward`.
pub(super) async fn gate_into(
    unit: &HostUnit,
    guard: &Guard,
    budget: &Budget,
    me: &str,
    conversation: &str,
    at_millis: i64,
) -> Result<(), Refusal> {
    let stays = open_stays(unit, conversation).await?;
    if stays.len() == 2 {
        let others: Vec<String> = stays
            .into_iter()
            .map(|s| s.person)
            .filter(|p| p != me)
            .collect();
        guard.allow_all(me, &others).await?;
    }
    if !budget.take(me, at_millis, 1) {
        return Err(rate_exceeded());
    }
    Ok(())
}

impl Handler<HostUnit> for MessageSend {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["conversation", "body", "inReplyTo", "mentions"], &[])?;
            let conversation = given
                .one("conversation")
                .ok_or_else(|| bad("`conversation` is needed"))?;
            let body = given.one("body").ok_or_else(|| bad("`body` is needed"))?;
            if body.chars().count() > MAX_BODY {
                return Err(bad(format!("`body` is longer than {MAX_BODY} characters")));
            }
            let me = caller_person(sent)?;
            // a conversation the caller is not in answers like one that is not there
            if !is_member(unit, &self.kinds.memberships, conversation, &me).await? {
                return Err(not_a_participant(conversation));
            }
            if let Some(reply_to) = given.one("inReplyTo") {
                let original = unit
                    .scoped(&self.kinds.messages)
                    .get(reply_to)
                    .await?
                    .filter(|m| !m.trashed)
                    .ok_or_else(|| unknown("message", reply_to))?;
                if !original
                    .fields
                    .get("context")
                    .is_some_and(|v| v.iter().any(|c| c == conversation))
                {
                    return Err(bad("`inReplyTo` is a message of another conversation"));
                }
            }
            let mentioned = mentions::parse(given.one("mentions"))?;
            mentions::check(unit, &self.kinds, conversation, &mentioned).await?;
            gate_into(
                unit,
                &self.guard,
                &self.budget,
                &me,
                conversation,
                sent.at().millis(),
            )
            .await?;
            let id = write_message(
                unit,
                &self.kinds,
                conversation,
                &me,
                body,
                given.one("inReplyTo"),
                &time_text(sent.at())?,
            )
            .await?;
            mentions::write(unit, &self.kinds, conversation, &id, &mentioned).await?;
            let mut done = Applied::default();
            done.record = id;
            "message-sent".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
