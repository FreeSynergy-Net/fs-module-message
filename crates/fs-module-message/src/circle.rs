//! Who changes the circle of a conversation: adding, removing and leaving.
//!
//! Pattern: Specification as decision objects (one rule = one object, the standard of `fs-kernel-decision`).

use fs_kernel_decision::{Decide, Ruling};

use crate::refusal::Refusal;

/// What a yes of these rules says: allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed;

/// Who is asking to remove whom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Removal<'a, P> {
    /// The person who asks.
    pub actor: &'a P,
    /// The person to remove.
    pub target: &'a P,
}

/// Anyone may leave (remove oneself); removing somebody else is the creator's act (M2).
#[derive(Clone, Debug)]
pub struct MayRemove<P> {
    creator: P,
}

impl<P> MayRemove<P> {
    /// The rule for a conversation started by `creator`.
    #[must_use]
    pub fn started_by(creator: P) -> Self {
        Self { creator }
    }
}

impl<P: PartialEq + Send + Sync> Decide<Removal<'_, P>> for MayRemove<P> {
    type Yes = Allowed;
    type No = Refusal;

    fn decide(&self, given: &Removal<'_, P>) -> Ruling<Allowed, Refusal> {
        if given.actor == given.target || *given.actor == self.creator {
            Ruling::Yes(Allowed)
        } else {
            Ruling::No(Refusal::NOT_THE_CREATOR)
        }
    }
}

/// Only somebody who is in the conversation now adds a person.
#[derive(Clone, Debug)]
pub struct MayAdd<P> {
    now_in: Vec<P>,
}

impl<P> MayAdd<P> {
    /// The rule for a conversation whose present participants are `now_in`.
    #[must_use]
    pub fn among(now_in: Vec<P>) -> Self {
        Self { now_in }
    }
}

impl<P: PartialEq + Send + Sync> Decide<P> for MayAdd<P> {
    type Yes = Allowed;
    type No = Refusal;

    fn decide(&self, actor: &P) -> Ruling<Allowed, Refusal> {
        if self.now_in.contains(actor) {
            Ruling::Yes(Allowed)
        } else {
            Ruling::No(Refusal::NOT_IN_THE_CONVERSATION)
        }
    }
}
