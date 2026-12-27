//! [`MessageReads`]: the read side of the message kind, as the guard needs it.
//!
//! Pattern: Port (shaped on the message KIND, not on one store): a read of the messages of a conversation, page
//! by page, and a lease so that only one engine guard is attached. The message module implements it today; a door
//! client implements it later.

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_objects::ObjectId;

use crate::sender_kind::SenderKind;
use crate::tool_call::ToolCall;

/// Where the next page starts. Opaque: pass back what a page returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryCursor(String);

impl EntryCursor {
    /// Rebuild a cursor from its text, for example after it crossed the wire.
    pub fn from_opaque(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text of the cursor.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One message as the guard reads it: who wrote it and which tool calls it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageEntry {
    /// The message.
    pub message: ObjectId,
    /// What its sender is.
    pub sender_kind: SenderKind,
    /// The tool calls it holds, as stored.
    pub calls: Vec<ToolCall>,
}

/// One page of messages, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntryPage {
    /// The messages of this page.
    pub items: Vec<MessageEntry>,
    /// Where the next page starts; `None` at the end.
    pub next: Option<EntryCursor>,
}

/// The right to be the one engine guard of a message module. Ends when dropped.
pub struct Lease(Option<Box<dyn FnOnce() + Send + Sync>>);

impl Lease {
    /// A lease that runs `release` once, when it is dropped.
    pub fn new(release: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self(Some(Box::new(release)))
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(release) = self.0.take() {
            release();
        }
    }
}

impl std::fmt::Debug for Lease {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lease").finish_non_exhaustive()
    }
}

/// What the guard reads of the message kind.
#[async_trait]
pub trait MessageReads: Send + Sync {
    /// The messages of `conversation`, newest first, one page after `after` (`None`: the first). The size of a page
    /// is the module's. A conversation that is not there is a `not-found` refusal.
    async fn entries(
        &self,
        conversation: ObjectId,
        after: Option<&EntryCursor>,
    ) -> Result<EntryPage, Refusal>;

    /// Claim the one place for an engine guard. While the lease lives, a second claim is refused (`engine-claimed`).
    fn claim(&self) -> Result<Lease, Refusal>;
}
