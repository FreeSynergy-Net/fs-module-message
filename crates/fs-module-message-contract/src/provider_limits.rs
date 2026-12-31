//! [`AccountLimits`] and [`FetchWait`]: what one account of a service may do, as data.
//!
//! Pattern: Value Object (data, never code): a connection reads its limits once at construction from its profile; the contract only
//! checks that no bound is zero where a bound is needed. `retry_after_floor` is a floor: a service that asks for a shorter wait is
//! still waited for at least the floor.

use std::time::Duration;

use fs_kernel_interfaces::module::Refusal;

use crate::provider_refusal::bad_limits;

/// The most characters one text may be, whatever a profile says.
pub const MAX_TEXT_CEILING: usize = 65_536;
/// The longest a fetch may wait, whatever a profile says.
pub const MAX_FETCH_WAIT_CEILING: Duration = Duration::from_secs(120);
/// The most items one fetch may bring, whatever a profile says.
pub const MAX_ITEMS_CEILING: usize = 1_000;

/// The limits of one account of one service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountLimits {
    max_text_chars: usize,
    max_items_per_fetch: usize,
    min_gap_per_target: Duration,
    retry_after_floor: Duration,
    max_fetch_wait: Duration,
}

impl AccountLimits {
    /// Checks the limits: the text bound, the item bound, the gap and the floor are not zero, and the text bound, the item bound and the
    /// fetch wait are within the ceilings of this crate. A zero `max_fetch_wait` is allowed (poll without waiting).
    pub fn new(
        max_text_chars: usize,
        max_items_per_fetch: usize,
        min_gap_per_target: Duration,
        retry_after_floor: Duration,
        max_fetch_wait: Duration,
    ) -> Result<Self, Refusal> {
        if max_text_chars == 0
            || max_text_chars > MAX_TEXT_CEILING
            || max_items_per_fetch == 0
            || max_items_per_fetch > MAX_ITEMS_CEILING
            || min_gap_per_target.is_zero()
            || retry_after_floor.is_zero()
            || max_fetch_wait > MAX_FETCH_WAIT_CEILING
        {
            return Err(bad_limits());
        }
        Ok(Self {
            max_text_chars,
            max_items_per_fetch,
            min_gap_per_target,
            retry_after_floor,
            max_fetch_wait,
        })
    }

    /// The longest text one send may carry, in characters.
    #[must_use]
    pub const fn max_text_chars(&self) -> usize {
        self.max_text_chars
    }

    /// The most items one fetch may bring.
    #[must_use]
    pub const fn max_items_per_fetch(&self) -> usize {
        self.max_items_per_fetch
    }

    /// The shortest time between two sends to one target.
    #[must_use]
    pub const fn min_gap_per_target(&self) -> Duration {
        self.min_gap_per_target
    }

    /// The wait to honour after a flood wait: what the service asked for, but never less than the floor.
    #[must_use]
    pub fn retry_after(&self, asked: Duration) -> Duration {
        asked.max(self.retry_after_floor)
    }

    /// The longest one fetch may wait for news (the door's own limit for this account).
    #[must_use]
    pub const fn max_fetch_wait(&self) -> Duration {
        self.max_fetch_wait
    }
}

/// How long one fetch waits for news: what the caller asked, never above the limit of the account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FetchWait(Duration);

impl FetchWait {
    /// The wait asked for, cut down to the limit of the account.
    #[must_use]
    pub fn bounded(asked: Duration, limits: &AccountLimits) -> Self {
        Self(asked.min(limits.max_fetch_wait))
    }

    /// The bounded wait.
    #[must_use]
    pub const fn duration(self) -> Duration {
        self.0
    }
}
