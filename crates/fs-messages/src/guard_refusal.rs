//! A guard's refusal, read as this crate's error.
//!
//! Pattern: Adapter: the hook traits answer with the door's `Refusal`; this is the one place that turns it into
//! `Error`, by the kind and the code of the refusal, never by its wording.

use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_module_messages_contract::refusal::DecisionRefusal;

use crate::error::Error;
use crate::guard_hook::DecisionProblem;

fn problem_of(why: DecisionRefusal) -> DecisionProblem {
    match why {
        DecisionRefusal::Stale => DecisionProblem::Stale,
        DecisionRefusal::Settled => DecisionProblem::Settled,
        DecisionRefusal::NotAskedOf => DecisionProblem::NotAskedOf,
        DecisionRefusal::Invalid => DecisionProblem::Invalid,
    }
}

impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        let detail = refusal.detail().to_string();
        if let Some(why) = DecisionRefusal::of(&refusal) {
            return Self::DecisionRefused {
                problem: problem_of(why),
                detail,
            };
        }
        if refusal.is(kinds::UNAVAILABLE) {
            Self::GuardUnavailable(detail)
        } else {
            Self::GuardRefused(detail)
        }
    }
}
