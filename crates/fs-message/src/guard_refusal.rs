//! A guard's refusal, read as this crate's error.
//!
//! Pattern: Adapter: the hook traits answer with the door's `Refusal`; this is the one place that turns it into
//! `Error`, by the kind and the code of the refusal, never by its wording.

use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_module_message_contract::refusal::{
    DECISION_INVALID, DECISION_NOT_ASKED_OF, DECISION_SETTLED, DECISION_STALE,
};

use crate::error::Error;
use crate::guard_hook::DecisionProblem;

fn problem_of(code: &str) -> Option<DecisionProblem> {
    match code {
        DECISION_STALE => Some(DecisionProblem::Stale),
        DECISION_SETTLED => Some(DecisionProblem::Settled),
        DECISION_NOT_ASKED_OF => Some(DecisionProblem::NotAskedOf),
        DECISION_INVALID => Some(DecisionProblem::Invalid),
        _ => None,
    }
}

impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        let detail = refusal.detail().to_string();
        if let Some(problem) = problem_of(&detail) {
            return Self::DecisionRefused { problem, detail };
        }
        if refusal.is(kinds::UNAVAILABLE) {
            Self::GuardUnavailable(detail)
        } else {
            Self::GuardRefused(detail)
        }
    }
}
