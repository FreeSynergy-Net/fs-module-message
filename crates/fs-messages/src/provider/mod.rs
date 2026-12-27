//! What a connector offers (ADR 0045); real connectors live in their own crates.

#[cfg(feature = "test-support")]
mod local;
mod outgoing;
mod raw;
mod traits;
mod turn;

#[cfg(feature = "test-support")]
pub use local::LocalProvider;
pub(crate) use outgoing::OutgoingBody;
pub use outgoing::{Outgoing, OutgoingAttachment, SendReceipt};
pub use raw::{FetchBatch, ProviderCursor, RawAttachment, RawMessage, RawToolCall};
pub use traits::Provider;
pub use turn::TurnScope;
