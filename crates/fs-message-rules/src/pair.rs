//! One conversation per pair: when `conversation.create` finds an untitled 1:1 between the same two persons, it is reused.
//!
//! Pattern: Specification as a decision object (the decision standard). `Nothing` = this conversation has no say (not the pair's).

use fs_kernel_decision::{Decide, Ruling};

use crate::refusal::Refusal;

/// What a yes says: reuse this conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reuse;

/// An existing conversation as the rule sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Existing<P> {
    /// Its title, if it has one (a titled conversation is never reused).
    pub title: Option<String>,
    /// The persons who are in now.
    pub now_in: Vec<P>,
}

/// The rule for the pair `(a, b)`.
#[derive(Clone, Debug)]
pub struct ReusePair<P> {
    a: P,
    b: P,
}

impl<P> ReusePair<P> {
    /// The rule for a conversation of these two persons.
    #[must_use]
    pub fn of(a: P, b: P) -> Self {
        Self { a, b }
    }
}

impl<P: PartialEq + Send + Sync> Decide<Existing<P>> for ReusePair<P> {
    type Yes = Reuse;
    type No = Refusal;

    fn decide(&self, existing: &Existing<P>) -> Ruling<Reuse, Refusal> {
        let is_pair = existing.title.is_none()
            && existing.now_in.len() == 2
            && existing.now_in.contains(&self.a)
            && existing.now_in.contains(&self.b);
        if is_pair {
            Ruling::Yes(Reuse)
        } else {
            Ruling::Nothing
        }
    }
}
