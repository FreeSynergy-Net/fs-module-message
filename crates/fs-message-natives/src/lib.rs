//! `fs-message-natives`: the words of the message module that the sheet cannot say (`conversation.create`, the two participant words,
//! `message.send`, `message.send-many`, `message.mark-read`), as handlers over the host of the sheet. The kinds, the fields, the texts and the declaration of every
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
mod errors;
mod kinds;
mod limits;
mod natives;
mod pages;

pub use kinds::{COMMANDS, Kinds};
pub use limits::{Budget, Limits, SHIPPED as SHIPPED_LIMITS};
pub use natives::{
    AddParticipant, ConversationCreate, ConversationStore, HostStore, MarkRead, MessageSend,
    RemoveParticipant, SendMany, WORDS, handlers, make_conversation, make_through,
};
pub use pages::{ConversationList, FORM_CONVERSATIONS, FORM_THREAD, Thread};
