//! [`SenderName`]: who a message says it is from, as the guard is asked about it.
//!
//! Pattern: Value Object (parse, don't validate): built once at the edge from the text a message carries; an empty
//! name is no name, so a lookup is never asked about nothing.

/// The name of a sender, never empty.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SenderName(String);

impl SenderName {
    /// The name in `text`, trimmed; `None` if nothing is left.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
