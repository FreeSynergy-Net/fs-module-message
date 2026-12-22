//! [`SenderKind`]: who wrote a message (ADR 0054).
//!
//! Pattern: Value object with a fail-safe default: unset and unrecognised values read as `unknown`.

use serde::{Deserialize, Serialize};

/// Who wrote a message (ADR 0054): from the sender's card, never a guess from the text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SenderKind {
    /// A person.
    Person,
    /// Plain software.
    Software,
    /// An AI, marked so that everyone can see it is not human.
    Ai,
    /// Not known. Unset and unrecognised values read as this.
    #[default]
    #[serde(other)]
    Unknown,
}
