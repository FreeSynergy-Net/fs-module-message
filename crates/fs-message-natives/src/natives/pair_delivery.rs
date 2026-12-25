//! The step of `message.send-many` that differs: bring the body to one person through the host's unit, as the caller.
//!
//! Pattern: Adapter (`HostDelivery` is the port `Delivery` of the rules over the host). Every check that can refuse a person runs BEFORE the
//! first write for them (N1); the guard has answered for the whole list before the first delivery; the real cause of a refusal and every
//! leftover stay in memory, written nowhere (no stderr, no tracing) until the object host has an owner log port (a card).

use std::collections::HashMap;

use fs_kernel_decision::{Decide as _, Ruling};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::KindName;
use fs_kernel_types::CheckedName as _;
use fs_message_rules::{Delivery, Existing, Recipient, Refusal as Rule, ReusePair};
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::RecordUnit as _;

use super::conversation_create::person_reference;
use super::made::{Leftover, make_conversation};
use super::message_send::write_message;
use super::stays::open_stays;
use crate::Kinds;
use crate::errors::{bad, refuse};
use crate::guard::{Answer, refusal_of};
use crate::kinds::MEMBERSHIP;

/// The step that differs: bring `body` to one recipient through the unit, as the caller.
pub(super) struct HostDelivery<'a> {
    pub(super) unit: &'a HostUnit,
    pub(super) kinds: &'a Kinds,
    pub(super) me: &'a str,
    pub(super) now: &'a str,
    /// The real cause of every refused recipient, in memory only (the answer of the command stays uniform).
    pub(super) causes: Vec<(String, Refusal)>,
    /// The caller's open 1:1 conversations by the other person, read once at the first recipient that needs it.
    pub(super) pairs: Option<HashMap<String, String>>,
    /// Conversations that were made without members and could not be put into the trash (kept in memory, with the person they were for).
    pub(super) leftovers: Vec<(String, Leftover)>,
    /// What the guard said about every person of the list (ONE call before the first write).
    pub(super) answers: HashMap<String, Answer>,
}

impl HostDelivery<'_> {
    /// The open untitled 1:1 conversations of the caller, by the other person (read only, ONCE per command): every conversation of the
    /// caller's open stays is read once, and the rule `ReusePair` decides whether it is the pair of the caller and that person. A
    /// conversation counts only when BOTH open stays exist (the rule reads the persons who are in now), so a half-written pair is never
    /// reused. When two conversations of one pair exist, the smaller id is the one that is used, so every command picks the same.
    async fn load_pairs(&self) -> Result<HashMap<String, String>, Refusal> {
        let kind = KindName::parse(MEMBERSHIP)
            .map_err(|_| refuse("internal", 500, "Membership is no kind name"))?;
        let mine = self
            .unit
            .referencing(&kind, "person", self.me, Trashed::Without)
            .await?;
        let mut pairs: HashMap<String, String> = HashMap::new();
        for stay in mine.iter().filter(|s| {
            s.stored
                .fields
                .get("leftAt")
                .is_none_or(|v| v.iter().all(String::is_empty))
        }) {
            let Some(conversation) = stay
                .stored
                .fields
                .get("conversation")
                .and_then(|v| v.first())
            else {
                continue;
            };
            let Some(record) = self
                .unit
                .scoped(&self.kinds.conversations)
                .get(conversation)
                .await?
                .filter(|c| !c.trashed)
            else {
                continue;
            };
            let title = record
                .fields
                .get("title")
                .and_then(|v| v.first())
                .filter(|t| !t.is_empty())
                .cloned();
            let now_in: Vec<String> = open_stays(self.unit, conversation)
                .await?
                .into_iter()
                .map(|s| s.person)
                .collect();
            let Some(other) = now_in.iter().find(|p| p.as_str() != self.me).cloned() else {
                continue;
            };
            let rule = ReusePair::of(self.me.to_owned(), other.clone());
            if matches!(rule.decide(&Existing { title, now_in }), Ruling::Yes(_)) {
                let slot = pairs.entry(other).or_insert_with(|| conversation.clone());
                if conversation < slot {
                    slot.clone_from(conversation);
                }
            }
        }
        Ok(pairs)
    }

    /// One delivery with its real cause; the caller of this turns any refusal into the one reason of the answer.
    async fn deliver_to(&mut self, to: &Recipient, body: &str) -> Result<(), Refusal> {
        // every check that can refuse comes before the first write (N1)
        let other = to.reference();
        if !person_reference(other) {
            return Err(bad(format!("{other:?} is no person reference")));
        }
        if other == self.me {
            return Err(bad(
                "a message to oneself is no 1:1 (a conversation with oneself is made by conversation.create)",
            ));
        }
        if self.pairs.is_none() {
            self.pairs = Some(self.load_pairs().await?);
        }
        let known = self.pairs.as_ref().and_then(|p| p.get(other)).cloned();
        let conversation = if let Some(found) = known {
            found
        } else {
            let made = make_conversation(
                self.unit,
                self.kinds,
                self.me,
                vec![self.me.to_owned(), other.to_owned()],
                None,
                self.now,
            )
            .await
            .map_err(|failed| {
                // the clean-up failed too: the leftover stays in memory with the cause of its recipient, written nowhere
                if let Some(left) = failed.leftover {
                    self.leftovers.push((other.to_owned(), left));
                }
                failed.refusal
            })?;
            // the pair is known from now on: a second line of the same person is never written twice
            if let Some(pairs) = self.pairs.as_mut() {
                pairs.insert(other.to_owned(), made.clone());
            }
            made
        };
        write_message(
            self.unit,
            self.kinds,
            &conversation,
            self.me,
            body,
            None,
            self.now,
        )
        .await?;
        Ok(())
    }
}

impl Delivery for HostDelivery<'_> {
    async fn deliver(&mut self, to: &Recipient, body: &str) -> Result<(), Rule> {
        // the guard first: a person who may not be paired gets nothing, no pair is made and nothing is read for them. A person the guard was
        // asked about and has no answer for is shut (in doubt shut); a line the guard was not asked about (no person, the caller) is refused
        // by `deliver_to` itself.
        let other = to.reference();
        let asked = person_reference(other) && other != self.me;
        let answer = self.answers.get(other).copied();
        let answer = if asked {
            Some(answer.unwrap_or(Answer::BlockedYou))
        } else {
            answer
        };
        if let Some(why) = answer.and_then(refusal_of) {
            let own = answer == Some(Answer::YouBlocked);
            self.causes.push((to.as_link(), why));
            return Err(if own {
                Rule::YOU_BLOCKED
            } else {
                Rule::NOT_REACHABLE
            });
        }
        match self.deliver_to(to, body).await {
            Ok(()) => Ok(()),
            Err(cause) => {
                self.causes.push((to.as_link(), cause));
                Err(Rule::NOT_REACHABLE)
            }
        }
    }
}
