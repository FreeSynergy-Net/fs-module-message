//! `message.send`: one message into a conversation the caller is in. The ONE record is the delivery to every participant: there is no
//! copy per person, and the sight rule of the sheet (memberships) is what shows it to them.
//!
//! Pattern: Command over the host's unit (Template method: the caller is a person, the caller is a participant, the reply points at a
//! message of the same conversation, then one write). The author is the caller, never an argument.

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write};

use super::member::{caller_person, is_member};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, time_text, unknown};

const KEY: &str = "message.send";
/// The longest body of one message, in characters.
pub const MAX_BODY: usize = 20_000;

/// `message.send {conversation, body, inReplyTo?}`.
pub struct MessageSend {
    kinds: Kinds,
}

impl MessageSend {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageSend {
    fn key(&self) -> &str {
        KEY
    }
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
            let mut fields = Fields::new();
            fields.insert("context".into(), vec![conversation.to_owned()]);
            if let Some(reply_to) = given.one("inReplyTo") {
                fields.insert("inReplyTo".into(), vec![reply_to.to_owned()]);
            }
            fields.insert("author".into(), vec![me]);
            fields.insert("body".into(), vec![body.to_owned()]);
            fields.insert("bodyMediaType".into(), vec!["plain".into()]);
            fields.insert("sent".into(), vec![time_text(sent.at())?]);
            fields.insert("delivery".into(), vec!["sent".into()]);
            fields.insert("encryption".into(), vec!["none".into()]);
            let made = unit
                .scoped(&self.kinds.messages)
                .write(vec![Write::create(fields)])
                .await?;
            let mut done = Applied::default();
            done.record = made.object;
            "message-sent".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
