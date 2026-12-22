//! How the hook traits say no: the door's `Refusal`, with a code of this contract as detail.
//!
//! Pattern: Result Object (reuse of `fs_kernel_interfaces::module::Refusal`, no second refusal type): a hook answers
//! with a refusal of the door's vocabulary and never with a module error. The codes are the detail words.

use fs_kernel_interfaces::module::{Refusal, kinds};

/// Detail code: digest or revision no longer match.
pub const DECISION_STALE: &str = "decision-stale";
/// Detail code: the call is settled.
pub const DECISION_SETTLED: &str = "decision-settled";
/// Detail code: the signer is not the person asked.
pub const DECISION_NOT_ASKED_OF: &str = "decision-not-asked-of-you";
/// Detail code: empty field, unknown option; bad, replayed or expired proof.
pub const DECISION_INVALID: &str = "decision-invalid";
/// Detail code: a guard is attached already (or the store is shared with it).
pub const GUARD_ATTACHED: &str = "guard-attached";
/// Detail code: another engine holds the claim on the messages.
pub const ENGINE_CLAIMED: &str = "engine-claimed";

/// The refusal of a decision; `code` is one of the `DECISION_*` codes. Nothing changed.
#[must_use]
pub fn decision_refused(code: &str) -> Refusal {
    match code {
        DECISION_STALE | DECISION_SETTLED => Refusal::saying(&kinds::CONFLICT, code),
        DECISION_NOT_ASKED_OF => Refusal::saying(&kinds::FORBIDDEN, code),
        _ => Refusal::saying(&kinds::INVALID, DECISION_INVALID),
    }
}

/// The guard cannot answer now: ask again.
#[must_use]
pub fn unavailable(detail: &str) -> Refusal {
    Refusal::saying(&kinds::UNAVAILABLE, detail)
}

/// Something is attached or claimed already; `code` is `GUARD_ATTACHED` or `ENGINE_CLAIMED`.
#[must_use]
pub fn already_held(code: &str) -> Refusal {
    Refusal::saying(&kinds::CONFLICT, code)
}

/// The conversation or message asked about is not there.
#[must_use]
pub fn not_found(detail: &str) -> Refusal {
    Refusal::saying(&kinds::NOT_FOUND, detail)
}
