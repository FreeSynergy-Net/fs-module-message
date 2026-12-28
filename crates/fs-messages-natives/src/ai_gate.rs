//! The gate of an AI seat: what the message module asks before an AI acts through one of its words.
//!
//! Pattern: Strategy (consumer-owned hook, like the pair guard): the message module calls this and never depends on the guard module that
//! answers it; the guard (`fs-operator-guard`, `CallCheck`) is wired in from outside. FAIL CLOSED: with no gate attached every ask is
//! refused, an answer that needs a person ([`AiVerdict::Ask`]) is a refusal for now, and so is every refusal; only [`AiVerdict::Allow`]
//! lets the word go on. The stop of the guard is read here too: while stopped the gate answers `Refuse`, so nothing else is needed.

use std::sync::Arc;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;

use crate::errors::refuse;

/// What the gate says about one call of an AI seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiVerdict {
    /// Go ahead (a snapshot: it cannot call back what has started).
    Allow,
    /// A person has to answer first; the question stands in the messenger. The word does not go on.
    Ask,
    /// No, with a stable code of the guard.
    Refuse(String),
}

/// The check of an AI seat's call.
#[async_trait]
pub trait AiCheck: Send + Sync {
    /// May the participant `profile` use `capability` with these `arguments`? The arguments are the call's own, as names and texts.
    async fn check(
        &self,
        profile: &str,
        capability: &str,
        arguments: &[(String, String)],
    ) -> AiVerdict;
}

/// The gate a word holds: attached, or not (then every AI call is refused).
#[derive(Clone, Default)]
pub struct AiGate(Option<Arc<dyn AiCheck>>);

impl AiGate {
    /// A gate that is attached.
    #[must_use]
    pub fn attached(check: Arc<dyn AiCheck>) -> Self {
        Self(Some(check))
    }

    /// No gate: every ask refuses (fail closed).
    #[must_use]
    pub fn none() -> Self {
        Self(None)
    }

    /// `Ok` only when the guard allows this call.
    ///
    /// # Errors
    /// `message.ai-gate-missing` when no gate is attached; `message.ai-needs-answer` when a person has to answer first;
    /// `message.ai-refused` (with the guard's code) when the guard says no. Nothing is written in any of these cases.
    pub async fn ask(
        &self,
        profile: &str,
        capability: &str,
        arguments: &[(String, String)],
    ) -> Result<(), Refusal> {
        let Some(check) = self.0.as_ref() else {
            return Err(refuse(
                "unsupported",
                501,
                "message.ai-gate-missing: no gate of AI seats is attached",
            ));
        };
        match check.check(profile, capability, arguments).await {
            AiVerdict::Allow => Ok(()),
            AiVerdict::Ask => Err(refuse(
                "forbidden",
                403,
                "message.ai-needs-answer: a person has to answer first",
            )),
            AiVerdict::Refuse(code) => Err(refuse(
                "forbidden",
                403,
                format!("message.ai-refused: {code}"),
            )),
        }
    }
}
