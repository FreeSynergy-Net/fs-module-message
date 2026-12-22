//! How the hook traits say no: the door's `Refusal`, with a code of this contract as detail.
//!
//! Pattern: Result Object (reuse of `fs_kernel_interfaces::module::Refusal`, no second refusal type): a hook answers
//! with a refusal of the door's vocabulary and never with a module error. [`DecisionRefusal`] is the closed set of
//! decision refusals, turned into a `Refusal` in ONE place (here) and read back by the same set.

use fs_kernel_interfaces::module::{Refusal, kinds};

const DECISION_STALE: &str = "decision-stale";
const DECISION_SETTLED: &str = "decision-settled";
const DECISION_NOT_ASKED_OF: &str = "decision-not-asked-of-you";
const DECISION_INVALID: &str = "decision-invalid";

/// Detail code: a guard is attached already.
pub const GUARD_ATTACHED: &str = "guard-attached";
/// Detail code: a provider is registered already, so a guard cannot get in first.
pub const PROVIDERS_REGISTERED: &str = "providers-registered";
/// Detail code: the guard sits on the module's own store.
pub const STORE_SHARED: &str = "store-shared";
/// Detail code: another engine holds the claim on the messages.
pub const ENGINE_CLAIMED: &str = "engine-claimed";

/// Why a decision was refused. Nothing changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionRefusal {
    /// Digest or revision no longer match.
    Stale,
    /// The call is settled.
    Settled,
    /// The signer is not the person asked.
    NotAskedOf,
    /// Empty field, unknown option; bad, replayed or expired proof.
    Invalid,
}

impl DecisionRefusal {
    /// The decision refusal a `Refusal` says, if it says one.
    #[must_use]
    pub fn of(refusal: &Refusal) -> Option<Self> {
        match refusal.detail() {
            DECISION_STALE => Some(Self::Stale),
            DECISION_SETTLED => Some(Self::Settled),
            DECISION_NOT_ASKED_OF => Some(Self::NotAskedOf),
            DECISION_INVALID => Some(Self::Invalid),
            _ => None,
        }
    }
}

impl From<DecisionRefusal> for Refusal {
    fn from(why: DecisionRefusal) -> Self {
        match why {
            DecisionRefusal::Stale => Refusal::saying(&kinds::CONFLICT, DECISION_STALE),
            DecisionRefusal::Settled => Refusal::saying(&kinds::CONFLICT, DECISION_SETTLED),
            DecisionRefusal::NotAskedOf => {
                Refusal::saying(&kinds::FORBIDDEN, DECISION_NOT_ASKED_OF)
            }
            DecisionRefusal::Invalid => Refusal::saying(&kinds::INVALID, DECISION_INVALID),
        }
    }
}

/// The guard cannot answer now: ask again.
#[must_use]
pub fn unavailable(detail: &str) -> Refusal {
    Refusal::saying(&kinds::UNAVAILABLE, detail)
}

/// Something is attached or claimed already; `code` is one of `GUARD_ATTACHED`, `PROVIDERS_REGISTERED`,
/// `STORE_SHARED` or `ENGINE_CLAIMED`.
#[must_use]
pub fn already_held(code: &str) -> Refusal {
    Refusal::saying(&kinds::CONFLICT, code)
}

/// The conversation or message asked about is not there.
#[must_use]
pub fn not_found(detail: &str) -> Refusal {
    Refusal::saying(&kinds::NOT_FOUND, detail)
}
