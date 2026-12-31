//! The one way the words about a single message (react, pin, save and their twins) ask for it: read through the host, not trashed, seen by
//! the caller. Everything else is the same refusal as an unknown id, so no word tells a stranger that a message exists.
//!
//! Pattern: Repository (a read-only question over the host's unit).

use fs_kernel_interfaces::module::Refusal;
use fs_object_host::HostUnit;
use fs_record_words::RecordUnit as _;

use super::member::conversation_of_seen_message;
use crate::Kinds;
use crate::errors::unknown;

/// The id of the conversation of message `id` when `person` sees the message.
///
/// # Errors
/// The refusal of an unknown id: the message is not there, is in the trash, or the person may not see it.
pub(super) async fn conversation_of(
    unit: &HostUnit,
    kinds: &Kinds,
    id: &str,
    person: &str,
) -> Result<String, Refusal> {
    let message = seen_message(unit, kinds, id, person).await?;
    message
        .fields
        .get("context")
        .and_then(|v| v.first())
        .cloned()
        .ok_or_else(|| unknown("message", id))
}

/// The message `id` itself when `person` sees it (same refusals as [`conversation_of`]).
///
/// # Errors
/// The refusal of an unknown id.
pub(super) async fn seen_message(
    unit: &HostUnit,
    kinds: &Kinds,
    id: &str,
    person: &str,
) -> Result<fs_record_words::Stored, Refusal> {
    let message = unit
        .scoped(&kinds.messages)
        .get(id)
        .await?
        .ok_or_else(|| unknown("message", id))?;
    if message.trashed {
        return Err(unknown("message", id));
    }
    conversation_of_seen_message(unit, &message, id, person).await?;
    Ok(message)
}
