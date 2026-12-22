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
}

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        kinds::FORBIDDEN
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed(self.code)
    }
}
