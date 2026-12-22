//! `fs-module-message-contract`: what crosses between the message module and the guard module.
//!
//! The tool-call values, the hook traits the guard implements ([`EngineGuard`], [`SenderLookup`]), the read port
//! the guard uses ([`MessageReads`]) and the attach trait ([`GuardAttach`]). Types and traits only: no
//! implementation and no storage. With the feature `conformance` it also brings a kit and an in-memory fake.
//!
//! Pattern: Facade: this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// `Refusal` is the one refusal type of the contracts (it is large, by design); the errors of every method are the
// refusals named in `refusal`, documented once there; the kit panics by design, naming the rule that broke.
#![allow(
    clippy::module_name_repetitions,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::result_large_err
)]

#[cfg(feature = "conformance")]
pub mod conformance;
mod engine_guard;
mod guard_attach;
mod message_action;
mod message_reads;
pub mod refusal;
mod risk_class;
mod sender_kind;
mod tool_call;
mod tool_call_kinds;
mod tool_call_risk;
mod turn_stop;

pub use engine_guard::{EngineGuard, SenderLookup};
pub use guard_attach::GuardAttach;
pub use message_action::MessageAction;
pub use message_reads::{EntryCursor, EntryPage, Lease, MessageEntry, MessageReads};
pub use risk_class::{risk_class_of, wire_risk_of};
pub use sender_kind::SenderKind;
pub use tool_call::{ToolCall, ToolCallDecision, ToolCallOption};
pub use tool_call_kinds::{ToolCallChoice, ToolCallKind, ToolCallOutcome, ToolCallState};
pub use tool_call_risk::ToolCallRisk;
pub use turn_stop::{TurnStop, TurnStopOutcome};
