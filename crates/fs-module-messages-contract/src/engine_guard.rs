//! [`EngineGuard`], [`SenderLookup`]: what the message module asks of a guard.
//!
//! Pattern: Strategy (consumer-owned hook): the message module calls these and never depends on the guard module,
//! which implements them. Answers are the door's `Refusal`, never a module error. Without an attached guard the
//! message module answers `Unsupported` for `decide` and `stop`, the safe default.

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_objects::ObjectId;

use crate::report_gate::ReportGate;
use crate::sender_kind::SenderKind;
use crate::sender_name::SenderName;
use crate::tool_call::ToolCallDecision;

/// What `Messenger::act` and `Messenger::stop` hand over.
#[async_trait]
pub trait EngineGuard: Send + Sync {
    /// `MessageAction::Decide`, handled here and nowhere else. A refusal says why (see `refusal`); nothing changed.
    async fn decide(
        &self,
        conversation: ObjectId,
        message: ObjectId,
        decision: ToolCallDecision,
    ) -> Result<(), Refusal>;

    /// `Conversation.stop`: ends its turns and settles its open calls as cancelled.
    async fn stop_conversation(&self, conversation: ObjectId) -> Result<(), Refusal>;

    /// May a report of a tool call from this sender land as it is? `Shut` while the program is stopped, not open,
    /// or cannot say: in doubt shut. A report is then kept as `cancelled`. The message module asks this under its
    /// write lock, so an answer must not wait for the guard's own writes.
    async fn open_for_reports(&self, sender: &SenderName) -> ReportGate;
}

/// The kind on a sender's card (ADR 0054). Answers `Unknown` for whom it does not know; never a guess from the
/// message. Implementations must not wait for the guard's own operations: the caller holds its write lock.
#[async_trait]
pub trait SenderLookup: Send + Sync {
    /// What this sender is.
    async fn sender_kind(&self, sender: &SenderName) -> SenderKind;
}
