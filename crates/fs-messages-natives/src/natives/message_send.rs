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
use super::stays::open_stays;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, time_text, unknown};
use crate::guard::Guard;
use crate::limits::{Budget, rate_exceeded};

const KEY: &str = "message.send";
/// The longest body of one message, in characters.
pub const MAX_BODY: usize = 20_000;

/// `message.send {conversation, body, inReplyTo?}`.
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

/// What is said: the body, the message it answers and the read-only mark of a text an AI wrote.
pub(super) struct Text<'a> {
    pub(super) body: &'a str,
    pub(super) reply_to: Option<&'a str>,
    pub(super) ai_marked: bool,
}

/// The ONE write of a message: the author is `author`, the delivery is the one record. The caller has checked the stay, the reply and the
/// body. Shared by `message.send` and `message.send-many`, so both write a message the same way.
pub(super) async fn write_message(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    author: &str,
    text: &Text<'_>,
    now: &str,
) -> Result<String, Refusal> {
    let (body, reply_to, ai_marked) = (text.body, text.reply_to, text.ai_marked);
    let mut fields = Fields::new();
    fields.insert("context".into(), vec![conversation.to_owned()]);
    if let Some(reply_to) = reply_to {
        fields.insert("inReplyTo".into(), vec![reply_to.to_owned()]);
    }
    fields.insert("author".into(), vec![author.to_owned()]);
    fields.insert("body".into(), vec![body.to_owned()]);
    fields.insert("bodyMediaType".into(), vec!["plain".into()]);
    fields.insert("sent".into(), vec![now.to_owned()]);
    fields.insert("delivery".into(), vec!["sent".into()]);
    fields.insert("encryption".into(), vec!["none".into()]);
    if ai_marked {
        // an AI wrote the text (a draft the person sent): the mark is read-only and always shown
        fields.insert("aiMarked".into(), vec!["true".into()]);
    }
    let made = unit
        .scoped(&kinds.message)
        .write(vec![Write::create(fields)])
        .await?;
    Ok(made.object)
}

impl Handler<HostUnit> for MessageSend {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["conversation", "body", "inReplyTo"], &[])?;
            let conversation = given
                .one("conversation")
                .ok_or_else(|| bad("`conversation` is needed"))?;
            let body = given.one("body").ok_or_else(|| bad("`body` is needed"))?;
            if body.chars().count() > MAX_BODY {
                return Err(bad(format!("`body` is longer than {MAX_BODY} characters")));
            }
            let me = caller_person(sent)?;
            let text = Text {
                body,
                reply_to: given.one("inReplyTo"),
                ai_marked: false,
            };
            let id = self.deliver(unit, sent, &me, conversation, &text).await?;
            let mut done = Applied::default();
            done.record = id;
            "message-sent".clone_into(&mut done.text);
            Ok(done)
        })
    }
}

impl MessageSend {
    /// Every check of a send and the ONE write: the caller is a participant, the reply is of the same conversation, a talk of two asks the
    /// guard of the pairs, the budget is spent, then the message is written with `me` as author. Shared by `message.send` and
    /// `draft.send`, so a refusal of one is the refusal of the other.
    pub(super) async fn deliver(
        &self,
        unit: &HostUnit,
        sent: &Stamped,
        me: &str,
        conversation: &str,
        text: &Text<'_>,
    ) -> Result<String, Refusal> {
        // a conversation the caller is not in answers like one that is not there
        if !is_member(unit, &self.kinds.membership, conversation, me).await? {
            return Err(not_a_participant(conversation));
        }
        if let Some(reply_to) = text.reply_to {
            let original = unit
                .scoped(&self.kinds.message)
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
        // a talk between two people: the other person may have blocked the caller (or the caller them) since it began
        let stays = open_stays(unit, conversation).await?;
        if stays.len() == 2 {
            let others: Vec<String> = stays
                .into_iter()
                .map(|s| s.person)
                .filter(|p| p != me)
                .collect();
            self.guard.allow_all(me, &others).await?;
        }
        if !self.budget.take(me, sent.at().millis(), 1) {
            return Err(rate_exceeded());
        }
        let id = write_message(
            unit,
            &self.kinds,
            conversation,
            me,
            text,
            &time_text(sent.at())?,
        )
        .await?;
        Ok(id)
    }
}
