//! The fifteen words of the module: their declaration (key, object, activity) and the handlers that serve them.
//!
//! Pattern: Registry (one list of the natives, so the host and the tests declare and serve the same words).

use fs_kernel_interfaces::object::Handler;
use fs_object_host::HostUnit;

use super::{
    AddParticipant, ConversationCreate, MarkRead, MarkUnread, MessageEdit, MessageForward,
    MessagePin, MessageReact, MessageSave, MessageSend, MessageUnpin, MessageUnreact,
    MessageUnsave, RemoveParticipant, SendMany,
};
use crate::Kinds;
use crate::guard::Guard;
use crate::limits::{Budget, Limits};

/// The fifteen words as `commands.toml` says them: key, object, activity. The host declares each next to the words of its kinds.
pub const WORDS: [(&str, &str, &str); 15] = [
    ("conversation.create", "Conversation", "Create"),
    ("conversation.add-participant", "Conversation", "Add"),
    ("conversation.remove-participant", "Conversation", "Remove"),
    ("message.send", "Message", "Create"),
    ("message.send-many", "Message", "Create"),
    ("message.mark-read", "Message", "Read"),
    ("message.mark-unread", "Message", "Read"),
    ("message.edit", "Message", "Update"),
    ("message.react", "Message", "Add"),
    ("message.unreact", "Message", "Remove"),
    ("message.pin", "Message", "Add"),
    ("message.unpin", "Message", "Remove"),
    ("message.save", "Message", "Add"),
    ("message.unsave", "Message", "Remove"),
    ("message.forward", "Message", "Create"),
];

/// The handlers of the natives over `kinds` and the `limits` of the module, to hand to `Natives::of`. The words that send share ONE
/// send budget (counted in memory) and ask the same `guard` of the pairs (none attached: every new pair and every send into a talk of two is refused), so a loop of `message.send` and `message.send-many` spends the same allowance.
#[must_use]
pub fn handlers(kinds: &Kinds, limits: &Limits, guard: &Guard) -> Vec<Box<dyn Handler<HostUnit>>> {
    let budget = Budget::of(limits);
    vec![
        Box::new(ConversationCreate::over(kinds.clone(), guard.clone())),
        Box::new(MessageSend::over(
            kinds.clone(),
            budget.clone(),
            guard.clone(),
        )),
        Box::new(SendMany::over(
            kinds.clone(),
            *limits,
            budget.clone(),
            guard.clone(),
        )),
        Box::new(MarkRead::over(kinds.clone())),
        Box::new(MarkUnread::over(kinds.clone())),
        Box::new(MessageEdit::over(kinds.clone())),
        Box::new(MessageReact::over(kinds.clone())),
        Box::new(MessageUnreact::over(kinds.clone())),
        Box::new(MessageForward::over(kinds.clone(), budget, guard.clone())),
        Box::new(MessagePin::over(kinds.clone())),
        Box::new(MessageUnpin::over(kinds.clone())),
        Box::new(MessageSave::over(kinds.clone())),
        Box::new(MessageUnsave::over(kinds.clone())),
        Box::new(AddParticipant::over(kinds.clone(), guard.clone())),
        Box::new(RemoveParticipant::over(kinds.clone())),
    ]
}
