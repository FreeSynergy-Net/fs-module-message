//! The values that cross the provider port: [`Outgoing`], [`Sent`], [`Incoming`], [`Fetched`] and the [`FetchCursor`].
//!
//! Pattern: Value Objects. Content of one platform goes to another only with the author's opt-in and with both sides linked: an
//! [`Outgoing`] that is a relay can only be made from a [`RelayOptIn`], and the provider refuses a relay to any target other than the
//! one the author linked. A message never carries a credential.

use crate::Address;

/// What the author of a message agreed to: it may be relayed from `source` to `target`, and both are linked by the author.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayOptIn {
    author: Address,
    source: Address,
    target: Address,
}

impl RelayOptIn {
    /// Records the opt-in. The caller holds the author's own, recorded agreement for exactly this source and this target.
    #[must_use]
    pub const fn given(author: Address, source: Address, target: Address) -> Self {
        Self {
            author,
            source,
            target,
        }
    }

    /// The author who agreed.
    #[must_use]
    pub const fn author(&self) -> &Address {
        &self.author
    }

    /// Where the message comes from.
    #[must_use]
    pub const fn source(&self) -> &Address {
        &self.source
    }

    /// Where the author linked it to go.
    #[must_use]
    pub const fn target(&self) -> &Address {
        &self.target
    }
}

/// Where the text of an outgoing message comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The sender wrote it for this target.
    Own,
    /// Taken from another place, with the author's opt-in.
    Relayed(RelayOptIn),
}

/// A message to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outgoing {
    text: String,
    origin: Origin,
}

impl Outgoing {
    /// A message the sender wrote for the target.
    #[must_use]
    pub fn own(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            origin: Origin::Own,
        }
    }

    /// A message taken from another place; there is no way to make one without the author's opt-in.
    #[must_use]
    pub fn relayed(text: impl Into<String>, opt_in: RelayOptIn) -> Self {
        Self {
            text: text.into(),
            origin: Origin::Relayed(opt_in),
        }
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Where it comes from.
    #[must_use]
    pub const fn origin(&self) -> &Origin {
        &self.origin
    }
}

/// A message the service took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    /// The service's own id of the new message.
    pub id: String,
}

/// A message that arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incoming {
    /// The service's own id of the message.
    pub id: String,
    /// The conversation it was written in.
    pub conversation: Address,
    /// Who wrote it.
    pub from: Address,
    /// The text.
    pub text: String,
}

/// Where the next fetch starts. Opaque: pass back what a fetch returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchCursor(String);

impl FetchCursor {
    /// Rebuild a cursor from its text, for example after it was stored.
    pub fn from_opaque(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text of the cursor.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What one fetch brought.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    /// The messages that arrived, oldest first.
    pub items: Vec<Incoming>,
    /// Where the next fetch starts (also when `items` is empty).
    pub next: FetchCursor,
}
