//! The words of the module that are not data. Each is a `Handler<HostUnit>`: it reads and writes through the unit of the host,
//! never through a store handle of its own.

mod conversation_create;
mod made;
mod mark_read;
mod mark_unread;
mod member;
mod mentions;
mod message_edit;
mod message_send;
mod pair_delivery;
mod participant;
mod react;
mod send_many;
mod stays;
mod unreact;
mod words;

pub use conversation_create::ConversationCreate;
#[cfg(feature = "test-kit")]
pub use made::{ConversationStore, Failed, Leftover, make_through};
pub use mark_read::MarkRead;
pub use mark_unread::MarkUnread;
pub use mentions::MAX_MENTIONS;
pub use message_edit::MessageEdit;
pub use message_send::MessageSend;
pub use participant::{AddParticipant, RemoveParticipant};
pub use react::MessageReact;
pub use send_many::SendMany;
pub use unreact::MessageUnreact;
pub use words::{WORDS, handlers};
