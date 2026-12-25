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

/// The conversation of a message, when `person` has an open stay in it; otherwise the message is as good as not there for them (the same
/// refusal as an unknown id, so no word answers "already ..." about a message the caller may not see).
pub(crate) async fn conversation_of_seen_message(
    unit: &HostUnit,
    kinds: &crate::Kinds,
    message: &fs_record_words::Stored,
    id: &str,
    person: &str,
) -> Result<(), Refusal> {
    let conversation = message
        .fields
        .get("context")
        .and_then(|v| v.first())
        .ok_or_else(|| crate::errors::unknown("message", id))?;
    if is_member(unit, &kinds.memberships, conversation, person).await? {
        Ok(())
    } else {
        Err(crate::errors::unknown("message", id))
    }
}
