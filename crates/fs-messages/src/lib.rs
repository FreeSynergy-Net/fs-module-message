//! `fs-messages`: program core of FreeSynergy.Messenger (no GUI, no RPC, no real connectors).
//!
//! One message model over `fs-objects` for mail, chat and agents (ADR 0018, 0054). Start with the
//! [`Messenger`] trait; [`MessengerRepo`] is its store-backed implementation. Connectors plug in as
//! [`Provider`]s. Encrypted only is enforced here, not in the providers. See `DESIGN.md`.
//!
//! Pattern: Facade: this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// Pedantic lints that would only add noise: every fallible fn returns the crate `Result`
// (documented once on `Error`), and results of pure getters are used by callers anyway.
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions
)]

mod cooldown;
mod directory;
mod draft;
mod error;
pub mod export;
mod gate;
mod guard_hook;
mod guard_refusal;
mod ingest;
mod ingest_rules;
mod judge;
mod listener;
mod messenger;
pub mod model;
pub mod provider;
mod receipts;
mod repo;
mod why_plain;
pub mod words;

pub use cooldown::{COOL_DOWN_SECS, Stage as CoolDown};
pub use directory::{LocalDirectory, Locality, NoLocals};
pub use draft::{Draft, DraftInfo};
pub use error::{Error, Result};
pub use guard_hook::{DecisionProblem, EngineGuard, SenderLookup};
pub use ingest::{Ingest, Ingested, SyncReport};
pub use judge::{Judgement, Refusal, Refused, judge, split};
pub use listener::{Listener, Subscription};
pub use messenger::{CONTRACT_VERSION, Messenger};
pub use model::*;
pub use provider::{
    FetchBatch, Outgoing, OutgoingAttachment, Provider, ProviderCursor, RawAttachment, RawMessage,
    RawToolCall, SendReceipt, TurnScope,
};
pub use receipts::{ReceiptChoice, receipts_both_ways};
pub use repo::{GuardPort, MessengerConfig, MessengerRepo};
pub use why_plain::{Facts as EncryptionFacts, Remedy, WhyNot, why_not};

/// A provider that keeps everything in memory, for tests and demos. Behind the feature `test-support`: in a normal build it could
/// claim end-to-end encryption while nothing leaves the process.
#[cfg(feature = "test-support")]
pub use provider::LocalProvider;
