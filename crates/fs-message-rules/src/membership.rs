//! Who sees what: the visibility rule over the stays of one person in one conversation.
//!
//! Pattern: Specification as a decision object (the decision standard, one rule = one object) - the natives and every read path of the
//! module ask [`Visibility`], so the rule stands once and the kit proves it without a host. `P` is whatever identifies a person.

use chrono::{DateTime, Utc};
use fs_kernel_decision::{Decide, Ruling};

use crate::refusal::Refusal;

/// One stay of one participant of one conversation (the owned part `Membership` of the sheet).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member<P> {
    /// The person.
    pub person: P,
    /// When the person joined.
    pub joined_at: DateTime<Utc>,
    /// When the person left; `None` while still in.
    pub left_at: Option<DateTime<Utc>>,
    /// The adder let this person read what was written before the join (M4); the default is data and is "no".
    pub shared_history: bool,
}

impl<P> Member<P> {
    /// A stay from the times the stores keep (milliseconds since the epoch); `None` when a time is no time. A `left` that is no time is
    /// the caller's to decide (a stay that has ended but cannot say when is closed at its join time, so it shows nothing).
    #[must_use]
    pub fn from_millis(
        person: P,
        joined: i64,
        left: Option<i64>,
        shared_history: bool,
    ) -> Option<Self> {
        let joined_at = DateTime::<Utc>::from_timestamp_millis(joined)?;
        let left_at = match left {
            Some(ms) => Some(DateTime::<Utc>::from_timestamp_millis(ms)?),
            None => None,
        };
        Some(Self {
            person,
            joined_at,
            left_at,
            shared_history,
        })
    }
}

/// What a yes of [`Visibility`] says: the message may be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen;

/// Visibility of the messages of one conversation for ONE person, from that person's stays. From the join time on; never the gap while
/// the person was out; what was written before the very first join only with shared history of that first stay.
#[derive(Clone, Debug)]
pub struct Visibility<P> {
    stays: Vec<Member<P>>,
}

impl<P> Visibility<P> {
    /// The rule for a person with these stays (none = never in the conversation).
    #[must_use]
    pub fn of(stays: Vec<Member<P>>) -> Self {
        Self { stays }
    }
}

impl<P: Send + Sync> Visibility<P> {
    /// The same decision for a message sent at `sent_millis` (milliseconds since the epoch, as the stores keep times); a time that is no
    /// time is NOT seen (fail closed).
    #[must_use]
    pub fn sees_at_millis(&self, sent_millis: i64) -> bool {
        DateTime::<Utc>::from_timestamp_millis(sent_millis)
            .is_some_and(|sent| matches!(self.decide(&sent), Ruling::Yes(_)))
    }
}

impl<P: Send + Sync> Decide<DateTime<Utc>> for Visibility<P> {
    type Yes = Seen;
    type No = Refusal;

    fn decide(&self, sent: &DateTime<Utc>) -> Ruling<Seen, Refusal> {
        let first = self.stays.iter().map(|s| s.joined_at).min();
        let seen = self.stays.iter().any(|s| {
            let in_stay = *sent >= s.joined_at && s.left_at.is_none_or(|left| *sent < left);
            let before_first =
                Some(s.joined_at) == first && *sent < s.joined_at && s.shared_history;
            in_stay || before_first
        });
        if seen {
            Ruling::Yes(Seen)
        } else {
            Ruling::No(Refusal::NOT_SEEN)
        }
    }
}
