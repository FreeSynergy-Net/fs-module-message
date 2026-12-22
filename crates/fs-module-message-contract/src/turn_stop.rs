//! [`TurnStop`], [`TurnStopOutcome`]: how one provider answered when asked to end its agent turns.
//!
//! Pattern: Value object (Result Object): one answer per provider, so a stop reports what it could not reach.

use fs_objects::ObjectId;

/// How one provider answered `stop_turns`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnStopOutcome {
    /// It says its turns have ended.
    Ended,
    /// It cannot end a turn. Its work may go on.
    Unsupported(String),
    /// It tried and failed. Its work may go on.
    Failed(String),
    /// It did not answer in time, or crashed. Its work may go on.
    NoAnswer,
}

/// One provider's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnStop {
    /// The account the provider is registered for.
    pub account: ObjectId,
    /// What it answered.
    pub outcome: TurnStopOutcome,
}
