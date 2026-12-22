//! The tool-call values and the sender kind, which now live in the contract crate.
//!
//! Pattern: Facade: a plain re-export keeps every path of this crate working. A `pub use` cannot carry
//! `#[deprecated]`, so the old paths stay and the CHANGELOG names the contract crate as the home.

pub use fs_module_message_contract::{
    MessageAction, SenderKind, ToolCall, ToolCallChoice, ToolCallDecision, ToolCallKind,
    ToolCallOption, ToolCallOutcome, ToolCallRisk, ToolCallState,
};
