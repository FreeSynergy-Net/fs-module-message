//! How a message provider says no: the door's `Refusal`, with a code of this contract as detail.
//!
//! Pattern: Result Object (reuse of `fs_kernel_interfaces::module::Refusal`, as in [`crate::refusal`]): every code of the provider port
//! is a constant here and is made in ONE place, so a caller reads the same word from every service.

use fs_kernel_interfaces::module::{Refusal, kinds};

/// Detail code: the scheme or the text of an address is not valid, or the address is of another service.
pub const BAD_ADDRESS: &str = "bad-address";
/// Detail code: the text to send is empty.
pub const BODY_EMPTY: &str = "body-empty";
/// Detail code: the text to send is longer than the limit of the account.
pub const BODY_TOO_LONG: &str = "body-too-long";
/// Detail code: a relayed message goes to another target than the one the author linked.
pub const RELAY_NOT_LINKED: &str = "relay-not-linked";
/// Detail code: the service does not give this ability.
pub const ABILITY_MISSING: &str = "ability-missing";
/// Detail code: the limits of an account are not valid (a zero where a bound is needed).
pub const BAD_LIMITS: &str = "bad-limits";
/// Detail code: a fetch brought more items than the limits allow, or an item is not valid (too long, a control character).
pub const FETCHED_REFUSED: &str = "fetched-refused";
/// Detail code: the service asks to wait (a flood wait); ask again after the floor of the limits.
pub const FLOOD_WAIT: &str = "flood-wait";

/// The address is not valid for this service.
#[must_use]
pub fn bad_address() -> Refusal {
    Refusal::saying(&kinds::INVALID, BAD_ADDRESS)
}

/// The text to send is empty.
#[must_use]
pub fn body_empty() -> Refusal {
    Refusal::saying(&kinds::INVALID, BODY_EMPTY)
}

/// The text to send is over the limit of the account.
#[must_use]
pub fn body_too_long() -> Refusal {
    Refusal::saying(&kinds::TOO_LARGE, BODY_TOO_LONG)
}

/// A relayed message was not linked to this target by its author.
#[must_use]
pub fn relay_not_linked() -> Refusal {
    Refusal::saying(&kinds::FORBIDDEN, RELAY_NOT_LINKED)
}

/// The service does not give the ability asked for.
#[must_use]
pub fn ability_missing() -> Refusal {
    Refusal::saying(&kinds::UNSUPPORTED, ABILITY_MISSING)
}

/// The limits are not valid.
#[must_use]
pub fn bad_limits() -> Refusal {
    Refusal::saying(&kinds::INVALID, BAD_LIMITS)
}

/// The service asks to wait; nothing was done.
#[must_use]
pub fn flood_wait() -> Refusal {
    Refusal::saying(&kinds::UNAVAILABLE, FLOOD_WAIT)
}

/// What a fetch brought is over the limits or not valid; nothing is handed up.
#[must_use]
pub fn fetched_refused() -> Refusal {
    Refusal::saying(&kinds::INVALID, FETCHED_REFUSED)
}
