//! Why a rule of this module says no: one small object with a fixed reason code, of the problem kind `forbidden`.
//!
//! Pattern: Strategy (the reason is an object the door and the UI read, never a bare string).

use fs_kernel_decision::{ProblemKind, ReasonCode, Why};
use fs_kernel_interfaces::module::kinds;

/// A refusal of one of the rules of the message module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    code: &'static str,
}

impl Refusal {
    /// Only the creator of a conversation removes somebody else (M2).
    pub const NOT_THE_CREATOR: Self = Self {
        code: "message.not-the-creator",
    };
    /// Only a person who is in the conversation adds somebody.
    pub const NOT_IN_THE_CONVERSATION: Self = Self {
        code: "message.not-in-the-conversation",
    };
    /// Only the author edits a message.
    pub const NOT_THE_AUTHOR: Self = Self {
        code: "message.not-the-author",
    };
    /// A message that reached a remote recipient cannot change here (M3).
    pub const REACHED_REMOTE: Self = Self {
        code: "message.reached-remote",
    };
    /// Not in the circle at that time (M4): the message does not exist for this person.
    pub const NOT_SEEN: Self = Self {
        code: "message.not-seen",
    };
    /// The list of recipients has no line.
    pub const NO_RECIPIENTS: Self = Self {
        code: "message.no-recipients",
    };
    /// A line of the list is not a person link `<kind>:<id>`.
    pub const BAD_LINK: Self = Self {
        code: "message.bad-recipient-link",
    };
    /// The body is empty.
    pub const NO_BODY: Self = Self {
        code: "message.no-body",
    };
    /// More lines than the limit of the module: nothing is sent.
    pub const TOO_MANY_RECIPIENTS: Self = Self {
        code: "message.too-many-recipients",
    };
    /// The caller blocked this person: said plainly, because it is the caller's own data and leaks nothing.
    pub const YOU_BLOCKED: Self = Self {
        code: "message.you-blocked-this-person",
    };
    /// This recipient cannot be reached safely or may not be written to by the caller (the reason of `message.send`).
    pub const NOT_REACHABLE: Self = Self {
        code: "message.recipient-not-reachable",
    };
}

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        kinds::FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(self.code)
    }
}
