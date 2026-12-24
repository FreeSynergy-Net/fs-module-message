//! The five words of the module: their declaration (key, object, activity) and the handlers that serve them.
//!
//! Pattern: Registry (one list of the natives, so the host and the tests declare and serve the same words).

use fs_kernel_interfaces::object::Handler;
use fs_object_host::HostUnit;

use super::{AddParticipant, ConversationCreate, MarkRead, MessageSend, RemoveParticipant};
use crate::Kinds;

/// The five words as `commands.toml` says them: key, object, activity. The host declares each next to the words of its kinds.
pub const WORDS: [(&str, &str, &str); 5] = [
    ("conversation.create", "Conversation", "Create"),
    ("conversation.add-participant", "Conversation", "Add"),
    ("conversation.remove-participant", "Conversation", "Remove"),
    ("message.send", "Message", "Create"),
    ("message.mark-read", "Message", "Read"),
];

/// The handlers of the natives over `kinds`, to hand to `Natives::of`.
#[must_use]
pub fn handlers(kinds: &Kinds) -> Vec<Box<dyn Handler<HostUnit>>> {
    vec![
        Box::new(ConversationCreate::over(kinds.clone())),
        Box::new(MessageSend::over(kinds.clone())),
        Box::new(MarkRead::over(kinds.clone())),
        Box::new(AddParticipant::over(kinds.clone())),
        Box::new(RemoveParticipant::over(kinds.clone())),
    ]
}
