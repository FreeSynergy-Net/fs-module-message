//! The pair guard: what the message module asks before it starts a talk between two people or writes into one.
//!
//! Pattern: Strategy (consumer-owned hook, like `EngineGuard` of the message contract): the message module calls this and never depends on
//! the module that implements it; the person module serves the answer from its block relation, a read word that answers per pair, never
//! the list. FAIL CLOSED: with no guard attached a new pair is refused and a send into a two-person conversation is refused; there is no
//! allow-all default (it would be a protection that protects nothing).

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;

use crate::errors::refuse;

/// What the guard says about one other person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nobody blocks anybody: the pair may be made and written to.
    Allowed,
    /// The caller blocked this person (the caller's own data: said plainly).
    YouBlocked,
    /// This person blocked the caller (said like any other refusal, never as a block).
    BlockedYou,
}

/// The guard of the pairs.
#[async_trait]
pub trait PairGuard: Send + Sync {
    /// The answers about `caller` and each of `others`, in the order of `others` (ONE call for a whole command, never one per line).
    /// An answer that is missing counts as [`Answer::BlockedYou`] (in doubt shut).
    async fn check(&self, caller: &str, others: &[String]) -> Vec<Answer>;
}

/// The guard a word holds: attached, or not (then the words that need it refuse).
#[derive(Clone, Default)]
pub struct Guard(Option<Arc<dyn PairGuard>>);

impl Guard {
    /// A guard that is attached.
    #[must_use]
    pub fn attached(guard: Arc<dyn PairGuard>) -> Self {
        Self(Some(guard))
    }

    /// No guard: every word that needs one refuses (fail closed).
    #[must_use]
    pub fn none() -> Self {
        Self(None)
    }

    /// The answer for each of `others` (one call), keyed by the person.
    ///
    /// # Errors
    /// `message.pair-guard-missing` when no guard is attached: nothing is asked and nothing is written.
    pub(crate) async fn answers(
        &self,
        caller: &str,
        others: &[String],
    ) -> Result<HashMap<String, Answer>, Refusal> {
        let guard = self.0.as_ref().ok_or_else(guard_missing)?;
        let said = guard.check(caller, others).await;
        Ok(others
            .iter()
            .enumerate()
            .map(|(i, person)| {
                (
                    person.clone(),
                    said.get(i).copied().unwrap_or(Answer::BlockedYou),
                )
            })
            .collect())
    }

    /// `Ok` when every one of `others` may be paired with the caller; the first that may not gives its refusal.
    ///
    /// # Errors
    /// The guard is missing, or somebody is blocked ([`refusal_of`]).
    pub(crate) async fn allow_all(&self, caller: &str, others: &[String]) -> Result<(), Refusal> {
        if others.is_empty() {
            return Ok(());
        }
        let answers = self.answers(caller, others).await?;
        for person in others {
            if let Some(why) = answers.get(person).and_then(|a| refusal_of(*a)) {
                return Err(why);
            }
        }
        Ok(())
    }
}

/// The refusal of a word for an answer; `None` for [`Answer::Allowed`].
pub(crate) fn refusal_of(answer: Answer) -> Option<Refusal> {
    match answer {
        Answer::Allowed => None,
        Answer::YouBlocked => Some(refuse("forbidden", 403, "message.you-blocked-this-person")),
        Answer::BlockedYou => Some(refuse("forbidden", 403, "message.recipient-not-reachable")),
    }
}

fn guard_missing() -> Refusal {
    refuse(
        "unsupported",
        501,
        "message.pair-guard-missing: no guard of the pairs is attached",
    )
}
