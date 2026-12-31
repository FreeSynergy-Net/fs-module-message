//! The values that cross the provider port: [`Outgoing`], [`Sent`], [`Incoming`], [`Fetched`] and the [`FetchCursor`].
//!
//! Pattern: Value Objects. Content of one platform goes to another only with the author's opt-in and with both sides linked: an
//! [`Outgoing`] that is a relay can only be made from a [`RelayOptIn`], and the provider refuses a relay to any target other than the
//! one the author linked. A message never carries a credential.

use crate::Address;

/// The record of an opt-in as the message module stores it: the author agreed that what they wrote in `source` may be relayed to
/// `target`. Plain data read from the store; it is not yet a proof. Made only by the store layer of the message module
/// ([`OptInRecord::from_stored_row`], a sealed constructor).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptInRecord {
    author: Address,
    source: Address,
    target: Address,
}

impl OptInRecord {
    /// Reads the record from the stored row. Only the store layer of the message module calls it (a sealed constructor, listed in the
    /// tool's `sealed-constructors.toml`).
    #[must_use]
    pub const fn from_stored_row(author: Address, source: Address, target: Address) -> Self {
        Self {
            author,
            source,
            target,
        }
    }

    /// Who agreed.
    #[must_use]
    pub const fn author(&self) -> &Address {
        &self.author
    }

    /// Where the author's text is.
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

/// What the author of a message agreed to, read from a stored record. The only door that makes one is
/// [`RelayOptIn::from_stored_record`], guarded by the sealed-constructor gate: no caller can write a consent of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayOptIn {
    author: Address,
    source: Address,
    target: Address,
}

impl RelayOptIn {
    /// Turns the stored record of an opt-in into the proof the port takes. Only the store layer of the message module calls it (a
    /// sealed constructor, listed in the tool's `sealed-constructors.toml`); every other caller gets its proof from that layer.
    #[must_use]
    pub fn from_stored_record(record: OptInRecord) -> Self {
        Self {
            author: record.author,
            source: record.source,
            target: record.target,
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

/// A message taken from one that arrived: who wrote the original, where, and what the author agreed to. `author` and `source` are those
/// of the arrived message itself, so the provider can check that the opt-in is the one of THIS message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relay {
    /// Who wrote the original.
    pub author: Address,
    /// The conversation it was written in.
    pub source: Address,
    /// What the author agreed to.
    pub opt_in: RelayOptIn,
}

/// Where the text of an outgoing message comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The sender wrote it for this target.
    Own,
    /// Taken from a message that arrived, with the author's opt-in.
    Relayed(Box<Relay>),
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

    /// A message taken from `original`: its text is the original's text, word for word (a connection may add its own frame, never
    /// other words under the author's name); there is no way to make one without the author's opt-in.
    #[must_use]
    pub fn relayed(original: &Incoming, opt_in: RelayOptIn) -> Self {
        Self {
            text: original.text.clone(),
            origin: Origin::Relayed(Box::new(Relay {
                author: original.from.clone(),
                source: original.conversation.clone(),
                opt_in,
            })),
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
