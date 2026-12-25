//! `conversation.create`: a conversation with its participants, in ONE write (the conversation and every membership, or nothing).
//!
//! Pattern: Command over the host's unit. The caller is always a participant and the creator; the participants are persons given by
//! reference (`with`, repeatable), each once. A conversation with the caller alone is allowed (notes to oneself). The reference of a
//! person is checked for its shape here; an untitled talk with one other person that the caller already has is REUSED (answer
//! `conversation-reused`), as `message.send-many` does; that the person exists on this installation is the person directory's answer (card).

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;

use super::made::make_conversation;
use super::member::caller_person;
use super::pair_delivery::pairs_of;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, time_text};
use crate::guard::Guard;

const KEY: &str = "conversation.create";
/// The most participants one conversation is made with in slice 1.
pub const MAX_PARTICIPANTS: usize = 50;

/// `conversation.create {with..., title?}`.
pub struct ConversationCreate {
    kinds: Kinds,
    guard: Guard,
}

impl ConversationCreate {
    /// The word over the kinds of the sheet; `guard` says whether the caller may start a talk with each person.
    #[must_use]
    pub fn over(kinds: Kinds, guard: Guard) -> Self {
        Self { kinds, guard }
    }
}

impl Keyed for ConversationCreate {
    fn key(&self) -> &str {
        KEY
    }
}

/// A person reference as the sheet holds it: `urn:uuid:<uuid>`.
pub(super) fn person_reference(text: &str) -> bool {
    text.strip_prefix("urn:uuid:")
        .is_some_and(|id| id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
}

impl Handler<HostUnit> for ConversationCreate {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["title"], &["with"])?;
            let me = caller_person(sent)?;
            let mut people: Vec<String> = vec![me.clone()];
            for text in given.all("with") {
                if !person_reference(text) {
                    return Err(bad(format!("`with`: {text:?} is no person reference")));
                }
                if people.iter().any(|p| p == text) {
                    continue;
                }
                people.push(text.to_owned());
            }
            if people.len() > MAX_PARTICIPANTS {
                return Err(bad(format!(
                    "at most {MAX_PARTICIPANTS} participants in one conversation"
                )));
            }
            // nobody who blocks the caller, nobody the caller blocked, is written into a new conversation (one call; fail closed)
            self.guard.allow_all(&me, &people[1..]).await?;
            // an untitled talk of two that the caller already has is reused (the same pair the sending words find): one talk per pair
            let untitled = given.one("title").is_none_or(str::is_empty);
            if untitled
                && people.len() == 2
                && let Some(existing) = pairs_of(unit, &self.kinds, &me).await?.get(&people[1])
            {
                let mut done = Applied::default();
                done.record.clone_from(existing);
                "conversation-reused".clone_into(&mut done.text);
                return Ok(done);
            }
            let id = make_conversation(
                unit,
                &self.kinds,
                &me,
                people,
                given.one("title"),
                &time_text(sent.at())?,
            )
            .await
            .map_err(|failed| failed.refusal)?;
            let mut done = Applied::default();
            done.record = id;
            "conversation-created".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
