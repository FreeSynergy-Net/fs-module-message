//! `fs-messages-natives`: the words of the message module that the sheet cannot say (`conversation.create`, the two participant words,
//! `message.send`, `message.send-many`, `message.mark-read`, `message.mark-unread`) and the computed form of the search, as handlers over the host of the sheet. The kinds, the fields, the texts and the declaration of every
//! command are data in `commands.toml`; what the host cannot do by itself is written here once: who belongs to a conversation, who may
//! send into it, what counts as read.
//!
//! Pattern: Command over the host's unit (Ports and Adapters): the host owns the one write path and the rule of who sees what; a
//! native only asks it. The caller of a word is the person of the connection, never an argument.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// `Refusal` is the one refusal type of the contract; the handlers are async by the trait.
#![allow(clippy::result_large_err)]

mod args;
mod drafts;
mod errors;
mod guard;
mod kinds;
mod limits;
mod natives;
mod pages;
mod search;

pub use drafts::{Drafts, FORM_DRAFTS};
pub use guard::{Answer, Guard, PairGuard};
pub use kinds::{COMMANDS, Kinds};
pub use limits::{Budget, Limits, SHIPPED as SHIPPED_LIMITS};
pub use natives::{
    AddParticipant, ConversationCreate, DraftCreate, DraftDelete, DraftEdit, DraftSend, MarkRead,
    MarkUnread, MessageEdit, MessageSend, RemoveParticipant, SendMany, facts, handlers,
};
pub use pages::{ConversationList, FORM_CONVERSATIONS, FORM_THREAD, Thread};
pub use search::{FORM_SEARCH, Search};

/// The port under the making of a conversation and its fake-friendly entry, for the rows of the tests only (a consumer never needs them).
#[cfg(feature = "test-kit")]
pub use natives::{ConversationStore, Failed, Leftover, make_through};
