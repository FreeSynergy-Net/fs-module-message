//! What the core asks of a guard: the decisions and stops it routes, and who a sender is.
//!
//! Pattern: Strategy: the hook traits now live in `fs-module-messages-contract`, which the core and the guard both
//! depend on. This file keeps the core's own `DecisionProblem` and re-exports the hooks.

pub use fs_module_messages_contract::{EngineGuard, SenderLookup};

/// Why a decision was refused: `Problem.type` of the contract (draft 0.4). On `Stale` and `Settled` a
/// `toolCall` event with the state as it really is follows, so a card can show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionProblem {
    /// Digest or revision no longer match.
    Stale,
    /// The call is settled.
    Settled,
    /// The signer is not the person asked.
    NotAskedOf,
    /// Empty field, unknown option; bad, replayed or expired proof.
    Invalid,
}

impl DecisionProblem {
    /// The URI for `Problem.type`.
    pub fn type_uri(self) -> &'static str {
        match self {
            Self::Stale => "https://freesynergy.net/problems/decision-stale",
            Self::Settled => "https://freesynergy.net/problems/decision-settled",
            Self::NotAskedOf => "https://freesynergy.net/problems/decision-not-asked-of-you",
            Self::Invalid => "https://freesynergy.net/problems/decision-invalid",
        }
    }
}
