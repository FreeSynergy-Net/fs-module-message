//! The contract values that the public items of this crate take or return.
//!
//! Pattern: Facade: `Message`, `Event`, `RawToolCall` and `act` carry these types, so they are re-exported from the
//! contract crate, their home. Every other contract value is used from `fs_module_messages_contract` directly.

pub use fs_module_messages_contract::{MessageAction, SenderKind, ToolCall};
