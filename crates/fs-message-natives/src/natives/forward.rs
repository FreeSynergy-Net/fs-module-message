//! `message.forward`: the caller passes one message they see on into a conversation they are in. The result is a NEW message written by the
//! caller (the author is the caller, never the original author) that says where it came from: `forwardedFrom` (the original message) and
//! `forwardedAuthor` (who wrote it), so the original author is named and nobody can pass a text off as the original author's own.
//!
//! Pattern: Command over the host's unit. The same gates as `message.send` stand between the caller and the new message: the caller is in
//! the target conversation, the guard of the pairs, the send budget. A message the caller does not see is as good as not there.

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::Fields;

use super::member::{caller_person, is_member};
use super::message_send::{MAX_BODY, gate_into, write_message_with};
use super::seen::seen_message;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, time_text, unknown};
use crate::guard::Guard;
use crate::limits::Budget;

const KEY: &str = "message.forward";

/// `message.forward {id, conversation}`.
pub struct MessageForward {
    kinds: Kinds,
    budget: Budget,
    guard: Guard,
}

impl MessageForward {
    /// The word over the kinds of the sheet, spending the send budget `message.send` spends and asking the same `guard`.
    #[must_use]
    pub fn over(kinds: Kinds, budget: Budget, guard: Guard) -> Self {
        Self {
            kinds,
            budget,
            guard,
        }
    }
}

impl Keyed for MessageForward {
    fn key(&self) -> &str {
        KEY
    }
}

impl Handler<HostUnit> for MessageForward {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "conversation"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let target = given
                .one("conversation")
                .ok_or_else(|| bad("`conversation`, where to forward it, is needed"))?;
            let me = caller_person(sent)?;
            let original = seen_message(unit, &self.kinds, id, &me).await?;
            // a conversation the caller is not in answers like one that is not there
            if !is_member(unit, &self.kinds.memberships, target, &me).await? {
                return Err(not_a_participant(target));
            }
            let body = original
                .fields
                .get("body")
                .and_then(|v| v.first())
                .ok_or_else(|| unknown("message", id))?;
            if body.chars().count() > MAX_BODY {
                return Err(bad(format!(
                    "the message is longer than {MAX_BODY} characters and cannot be forwarded"
                )));
            }
            let author = original
                .fields
                .get("author")
                .and_then(|v| v.first())
                .ok_or_else(|| unknown("message", id))?;
            gate_into(
                unit,
                &self.guard,
                &self.budget,
                &me,
                target,
                sent.at().millis(),
            )
            .await?;
            let mut extra = Fields::new();
            extra.insert("forwardedFrom".into(), vec![id.to_owned()]);
            extra.insert("forwardedAuthor".into(), vec![author.clone()]);
            // what the original is stays true of the copy: an AI-marked message is not turned into a person's words, and the media type is kept
            if original
                .fields
                .get("aiMarked")
                .and_then(|v| v.first())
                .is_some_and(|t| t == "true")
            {
                extra.insert("aiMarked".into(), vec!["true".to_owned()]);
            }
            if let Some(media) = original.fields.get("bodyMediaType") {
                extra.insert("bodyMediaType".into(), media.clone());
            }
            let made = write_message_with(
                unit,
                &self.kinds,
                target,
                &me,
                body,
                None,
                &time_text(sent.at())?,
                extra,
            )
            .await?;
            let mut done = Applied::default();
            done.record = made;
            "message-forwarded".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
