//! The limits of the module as data (`data/limits.toml`) and the send budget of one person.
//!
//! Pattern: Value Object (the limits, read once at start) and a small Registry (the budget: who sent how many messages in the window,
//! kept in memory, shared by the words that send). Deviation: the budget is not persistent (a restart resets it); that is a named limit
//! of this slice, never hidden.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_interfaces::module::Refusal;

use crate::errors::bad;

/// The shipped limits (the file `data/limits.toml` at the root of the repository).
pub const SHIPPED: &str = include_str!("../../../data/limits.toml");

/// The limits of the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most recipient lines of one `message.send-many`.
    pub max_recipients: usize,
    /// The longest body of one `message.send-many`, in bytes.
    pub max_body_bytes: usize,
    /// The longest list of recipients of one `message.send-many`, in bytes.
    pub max_list_bytes: usize,
    /// The length of the send budget window, in seconds.
    pub window_seconds: u32,
    /// The most delivered messages of one person in one window.
    pub max_messages_per_window: usize,
}

impl Limits {
    /// The shipped limits.
    ///
    /// # Panics
    /// When the shipped file is not valid: a row of the tests proves it is.
    #[must_use]
    pub fn shipped() -> Self {
        Self::parse(SHIPPED).expect("the shipped limits are valid")
    }

    /// The limits written in `text` (TOML); every key is needed and every number is above zero.
    ///
    /// # Errors
    /// A refusal that names the key that is missing, is no whole number or is zero.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let table: toml::Table = text
            .parse()
            .map_err(|why| bad(format!("the limits are no TOML: {why}")))?;
        let number = |key: &str| -> Result<u32, Refusal> {
            table
                .get(key)
                .and_then(toml::Value::as_integer)
                .filter(|n| *n > 0)
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| {
                    bad(format!(
                        "the limit `{key}` is missing or is no number above zero"
                    ))
                })
        };
        Ok(Self {
            max_recipients: number("max_recipients")? as usize,
            max_body_bytes: number("max_body_bytes")? as usize,
            max_list_bytes: number("max_list_bytes")? as usize,
            window_seconds: number("window_seconds")?,
            max_messages_per_window: number("max_messages_per_window")? as usize,
        })
    }
}

/// The send budget: the delivered messages of each person inside the window, counted in memory.
#[derive(Clone, Debug)]
pub struct Budget {
    window_millis: i64,
    most: usize,
    sent: Arc<Mutex<HashMap<String, VecDeque<i64>>>>,
}

impl Budget {
    /// A budget with the window and the count of `limits`.
    #[must_use]
    pub fn of(limits: &Limits) -> Self {
        Self {
            window_millis: i64::from(limits.window_seconds) * 1000,
            most: limits.max_messages_per_window,
            sent: Arc::default(),
        }
    }

    /// Takes `count` deliveries of `person` at `now_millis` out of the budget in ONE step under the lock (old entries leave the window,
    /// the room is checked, the deliveries are counted together): `true` when the budget carried them, `false` when it did not (then
    /// nothing is counted). A check and a count in two steps would let commands in flight at the same time each pass the check.
    #[must_use]
    pub fn take(&self, person: &str, now_millis: i64, count: usize) -> bool {
        let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        let times = sent.entry(person.to_owned()).or_default();
        while times
            .front()
            .is_some_and(|t| now_millis.saturating_sub(*t) >= self.window_millis)
        {
            times.pop_front();
        }
        if self.most.saturating_sub(times.len()) < count {
            return false;
        }
        times.extend(std::iter::repeat_n(now_millis, count));
        true
    }
}

/// The refusal of a command that the send budget of the caller cannot carry: nothing of it is done.
pub(crate) fn rate_exceeded() -> Refusal {
    crate::errors::refuse(
        "rate-limited",
        429,
        "message.send-rate-exceeded: the send budget of this person is spent for now",
    )
}

#[cfg(test)]
mod tests {
    use super::{Budget, Limits};

    #[test]
    fn the_shipped_limits_are_valid_and_say_what_the_file_says() {
        let l = Limits::shipped();
        assert_eq!(l.max_recipients, 100);
        assert_eq!(l.max_messages_per_window, 1000);
    }

    #[test]
    fn a_missing_or_zero_limit_is_refused_by_name() {
        let zero = Limits::parse("max_recipients = 0").unwrap_err();
        assert!(format!("{zero:?}").contains("max_recipients"), "{zero:?}");
        assert!(Limits::parse("not toml =").is_err());
    }

    #[test]
    fn the_budget_runs_out_inside_the_window_and_comes_back_after_it() {
        let mut l = Limits::shipped();
        l.window_seconds = 10;
        l.max_messages_per_window = 2;
        let b = Budget::of(&l);
        assert!(b.take("ann", 0, 1));
        assert!(b.take("ann", 1_000, 1));
        assert!(!b.take("ann", 2_000, 1), "spent");
        assert!(b.take("bob", 2_000, 2), "the budget is of one person");
        assert!(b.take("ann", 10_000, 1), "the first one left the window");
        assert!(
            !b.take("ann", 10_500, 2),
            "a take that does not fit counts nothing"
        );
        assert!(b.take("ann", 11_000, 1));
    }

    #[test]
    fn takes_in_flight_at_once_never_spend_more_than_the_budget() {
        let mut l = Limits::shipped();
        l.max_messages_per_window = 50;
        let b = Budget::of(&l);
        let won: usize = (0..8)
            .map(|_| {
                let b = b.clone();
                std::thread::spawn(move || usize::from(b.take("ann", 0, 10)))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|t| t.join().unwrap())
            .sum();
        assert_eq!(
            won, 5,
            "five takes of ten fit in fifty, the other three are refused"
        );
    }
}
