//! Value types of the messenger; names mirror `messenger.capnp` (draft 0.3), no generated types.

mod account;
mod attachment;
mod conversation;
mod event;
mod external_id;
mod kinds;
mod message;
mod page;
mod plan;
mod search;
mod tool_call_reexport;
mod usage;

pub use account::{Account, AccountSetup};
pub use attachment::{Attachment, Reaction};
pub use conversation::ConversationSummary;
pub use event::{Event, EventFilter, StateChange, TextChunk, TextPart, ToolCallChange};
pub use external_id::{ExternalId, MESSAGE_ID};
pub use kinds::{DeliveryState, Encryption, Kind, SignatureCheck};
pub(crate) use message::StoredForm;
pub use message::{Message, MessageSummary};
pub use page::{ConversationPage, Cursor, MessagePage, Page};
pub use plan::EncryptionPlan;
pub use search::SearchFilter;
pub use tool_call_reexport::{
    MessageAction, SenderKind, ToolCall, ToolCallChoice, ToolCallDecision, ToolCallKind,
    ToolCallOption, ToolCallOutcome, ToolCallRisk, ToolCallState,
};
pub use usage::Usage;
