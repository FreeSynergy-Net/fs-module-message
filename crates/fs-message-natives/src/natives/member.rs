//! Who is in a conversation: the open stays of the memberships, read through the host (so the sight rule applies).
//!
//! Pattern: Repository (a read-only question over the host's unit; the host owns the sight rule).

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::module::{Context, Initiator};
use fs_kernel_interfaces::object::{KindName, Stamped};
use fs_kernel_types::{BasicValue as _, CheckedName as _};
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::ResolvedKind;

use crate::errors::{not_a_person, refuse};
use crate::kinds::MEMBERSHIP;

/// The person of the connection, as the text a record holds; an AI or a bot seat is refused.
pub(crate) fn caller_person(sent: &Stamped) -> Result<String, Refusal> {
    let who: &Context = sent.who();
    if who.initiator() != Initiator::Person {
        return Err(not_a_person());
    }
    Ok(who.person().id.canonical())
}

/// Whether `person` has an OPEN stay in the conversation `conversation` (a membership with no `leftAt`).
pub(crate) async fn is_member(
    unit: &HostUnit,
    _memberships: &ResolvedKind,
    conversation: &str,
    person: &str,
) -> Result<bool, Refusal> {
    let kind = KindName::parse(MEMBERSHIP)
        .map_err(|_| refuse("internal", 500, "Membership is no kind name"))?;
    let stays = unit
        .referencing(&kind, "conversation", conversation, Trashed::Without)
        .await?;
    Ok(stays.iter().any(|stay| {
        let f = &stay.stored.fields;
        f.get("person")
            .is_some_and(|v| v.iter().any(|p| p == person))
            && f.get("leftAt")
                .is_none_or(|v| v.iter().all(String::is_empty))
    }))
}

/// Whether `person` may see `message` (a record of a message in the conversation of its `context`): the person has an OPEN stay, and the
/// message was sent inside the window the stays of the person give (`Visibility`: from the join time on, never the gap while out, what was
/// written before the very first join only with shared history). Otherwise the message is as good as not there for them: the same refusal as
/// an unknown id, so no word answers "already ..." about a message the caller may not see (an unreadable time is not seen: fail closed).
pub(crate) async fn conversation_of_seen_message(
    unit: &HostUnit,
    _kinds: &crate::Kinds,
    message: &fs_record_words::Stored,
    id: &str,
    person: &str,
) -> Result<(), Refusal> {
    let conversation = message
        .fields
        .get("context")
        .and_then(|v| v.first())
        .ok_or_else(|| crate::errors::unknown("message", id))?;
    let kind = KindName::parse(MEMBERSHIP)
        .map_err(|_| refuse("internal", 500, "Membership is no kind name"))?;
    let stays = unit
        .referencing(&kind, "conversation", conversation, Trashed::Without)
        .await?;
    let millis = |text: Option<&String>| {
        text.filter(|t| !t.is_empty())
            .and_then(|t| fs_kernel_types::Utc::parse(t).ok())
            .map(|t| t.millis())
    };
    let mut open = false;
    let mut members = Vec::new();
    for stay in &stays {
        let f = &stay.stored.fields;
        if !f
            .get("person")
            .is_some_and(|v| v.iter().any(|p| p == person))
        {
            continue;
        }
        let left_text = f.get("leftAt").and_then(|v| v.first());
        let left = millis(left_text);
        // a closed stay whose end cannot be read counts as closed at the epoch (sees nothing), never as open
        let ended = left_text.is_some_and(|t| !t.is_empty());
        open |= !ended;
        let Some(joined) = millis(f.get("joinedAt").and_then(|v| v.first())) else {
            continue;
        };
        // a stay that has ended but cannot say when is closed at its join time (it shows nothing), never open
        let left_ms = ended.then(|| left.unwrap_or(joined));
        let shared = f
            .get("sharedHistory")
            .is_some_and(|v| v.first().is_some_and(|t| t == "true"));
        if let Some(member) =
            fs_message_rules::Member::from_millis(person.to_owned(), joined, left_ms, shared)
        {
            members.push(member);
        }
    }
    let sent = millis(message.fields.get("sent").and_then(|v| v.first()));
    let seen =
        open && sent.is_some_and(|ms| fs_message_rules::Visibility::of(members).sees_at_millis(ms));
    if seen {
        Ok(())
    } else {
        Err(crate::errors::unknown("message", id))
    }
}
