//! Who edits a message: its author only, and not after a remote recipient got it (M3: the remote copy cannot change).
//!
//! Pattern: Specification as a decision object (the decision standard).

use fs_kernel_decision::{Decide, Ruling};

use crate::circle::Allowed;
use crate::refusal::Refusal;

/// The edit rule of one message.
#[derive(Clone, Debug)]
pub struct MayEdit<P> {
    author: P,
    reached_remote: bool,
}

impl<P> MayEdit<P> {
    /// The rule for a message written by `author`; `reached_remote` is true once a provider took it.
    #[must_use]
    pub fn of(author: P, reached_remote: bool) -> Self {
        Self {
            author,
            reached_remote,
        }
    }
}

impl<P: PartialEq + Send + Sync> Decide<P> for MayEdit<P> {
    type Yes = Allowed;
    type No = Refusal;

    fn decide(&self, actor: &P) -> Ruling<Allowed, Refusal> {
        if *actor != self.author {
            Ruling::No(Refusal::NOT_THE_AUTHOR)
        } else if self.reached_remote {
            Ruling::No(Refusal::REACHED_REMOTE)
        } else {
            Ruling::Yes(Allowed)
        }
    }
}
