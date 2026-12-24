//! The refusals of the natives: one place for the words a caller reads.
//!
//! Pattern: Factory (every refusal of the module is made here).

use fs_kernel_interfaces::module::Refusal;

pub(crate) fn refuse(kind: &str, status: u16, detail: impl Into<String>) -> Refusal {
    Refusal::from_wire(kind, status, &detail.into(), None)
}

pub(crate) fn bad(why: impl Into<String>) -> Refusal {
    refuse("bad-arguments", 400, why)
}

/// A caller that is no person (an AI or a bot seat): the words of a conversation are a person's own in slice 1.
pub(crate) fn not_a_person() -> Refusal {
    refuse(
        "forbidden",
        403,
        "this word is a person's own: an AI or a bot seat may not ask it",
    )
}

/// The record is not there, or the reader does not see it: the same answer for both.
pub(crate) fn unknown(what: &str, id: &str) -> Refusal {
    refuse("unknown-record", 404, format!("no {what} {id}"))
}

/// The caller is no participant of the conversation: the same answer as an unknown conversation, so nothing says it exists.
pub(crate) fn not_a_participant(id: &str) -> Refusal {
    unknown("conversation", id)
}

/// The time of a command as the text a `dateTime` field holds; a time that has no text form is a fault of the system, not of the caller.
pub(crate) fn time_text(at: fs_kernel_types::Utc) -> Result<String, Refusal> {
    at.to_rfc3339()
        .ok_or_else(|| refuse("internal", 500, "the time of the command has no text form"))
}
