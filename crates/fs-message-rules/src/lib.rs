//! `fs-message-rules`: the participant rules of the Message module as decision objects: who sees a conversation and from when,
//! who may add or remove a participant, who may edit a message, and when an open pair of people reuses an existing conversation.
//! The kinds and words of the module are data in `sheet/commands.toml`; this crate holds only the rules that are not data.
//!
//! Pattern: Strategy (one decision object per question, answering yes, no or what is missing); no storage here.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod circle;
mod edit;
mod membership;
mod pair;
mod refusal;
mod send_many;

pub use circle::{Allowed, MayAdd, MayRemove, Removal};
pub use edit::MayEdit;
pub use membership::{Member, Seen, Visibility};
pub use pair::{Existing, Reuse, ReusePair};
pub use refusal::Refusal;
pub use send_many::{Delivery, Item, MAX_RECIPIENTS, Recipient, Recipients, Row, send_many};
