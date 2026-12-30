//! The mentions of one message: the persons the author named when sending (`mentions` of `message.send`, one person per line).
//!
//! Pattern: Value Object (the checked list) + Command helper (the write). A mention is set by the sending word only, from what the author
//! named: never read out of the text by a viewer. Every mentioned person must be a participant of the conversation, so a mention can
//! never carry a stranger's name or tell a non-participant that a message exists.

use fs_kernel_interfaces::module::Refusal;
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write};

use super::member::is_member;
use crate::Kinds;
use crate::errors::bad;

/// The most persons one message may mention.
pub const MAX_MENTIONS: usize = 20;

/// The persons of the list: empty lines are skipped, a repeated person is dropped; at most [`MAX_MENTIONS`].
///
/// # Errors
/// A refusal when the list is longer than [`MAX_MENTIONS`] lines.
pub(super) fn parse(list: Option<&str>) -> Result<Vec<String>, Refusal> {
    let mut seen: Vec<String> = Vec::new();
    for line in list.unwrap_or_default().lines().map(str::trim) {
        if !line.is_empty() && !seen.iter().any(|s| s == line) {
            seen.push(line.to_owned());
        }
    }
    if seen.len() > MAX_MENTIONS {
        return Err(bad(format!(
            "`mentions` names more than {MAX_MENTIONS} persons"
        )));
    }
    Ok(seen)
}

/// Every mentioned person is a participant of the conversation, else the whole send is refused before anything is written.
///
/// # Errors
/// A refusal that names the first mentioned person who is no participant.
pub(super) async fn check(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    mentioned: &[String],
) -> Result<(), Refusal> {
    for person in mentioned {
        if !is_member(unit, &kinds.memberships, conversation, person).await? {
            return Err(bad(format!(
                "`mentions`: {person} is no participant of the conversation"
            )));
        }
    }
    Ok(())
}

/// Writes one `Mention` per mentioned person of the message just made.
///
/// # Errors
/// The host's refusal when the write fails (the message is then already there without its mentions).
pub(super) async fn write(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    message: &str,
    mentioned: &[String],
) -> Result<(), Refusal> {
    if mentioned.is_empty() {
        return Ok(());
    }
    let writes: Vec<Write> = mentioned
        .iter()
        .map(|person| {
            let mut fields = Fields::new();
            fields.insert("message".into(), vec![message.to_owned()]);
            fields.insert("context".into(), vec![conversation.to_owned()]);
            fields.insert("person".into(), vec![person.clone()]);
            Write::create(fields)
        })
        .collect();
    unit.scoped(&kinds.mentions).write(writes).await?;
    Ok(())
}
