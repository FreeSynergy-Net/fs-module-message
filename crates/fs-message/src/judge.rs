//! The send judge: every recipient is judged, and one refusal refuses the whole send.
//!
//! Pattern: Specification (one rule per recipient) inside a Template method (ask the directory, ask the provider only about the
//! remote ones, collect, decide once). Nothing is written and nothing is sent before the verdict (ADR 0018). A provider's word about
//! where the bytes go is never trusted: "local" is the directory's answer, never a provider's claim.

use crate::directory::{LocalDirectory, Locality};
use crate::error::{Error, Result};
use crate::model::{Encryption, EncryptionPlan};

/// Why one recipient is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A remote recipient, and the way found is not end-to-end (ADR 0018).
    NotEndToEnd(Encryption),
    /// A remote recipient without a usable key.
    NoKey,
}

impl Refusal {
    /// The text object that says it (a named word, never a bare sentence).
    pub fn word(&self) -> &'static str {
        match self {
            Self::NotEndToEnd(_) => "message.refused.not-end-to-end",
            Self::NoKey => "message.refused.no-key",
        }
    }
}

/// One refused recipient and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The recipient as given.
    pub recipient: String,
    /// The reason.
    pub reason: Refusal,
}

/// The verdict over all recipients of one send.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Judgement {
    /// Delivered by a write into this store.
    pub local: Vec<String>,
    /// Handed to the provider, each with an end-to-end way.
    pub remote: Vec<String>,
}

impl Judgement {
    /// Whether the send has no recipient at all.
    pub fn is_empty(&self) -> bool {
        self.local.is_empty() && self.remote.is_empty()
    }
}

/// Split `recipients` by the directory.
pub async fn split(
    directory: &dyn LocalDirectory,
    recipients: &[String],
) -> (Vec<String>, Vec<String>) {
    let mut local = Vec::new();
    let mut remote = Vec::new();
    for r in recipients {
        match directory.locality(r).await {
            Locality::Local => local.push(r.clone()),
            Locality::Elsewhere => remote.push(r.clone()),
        }
    }
    (local, remote)
}

/// Judge the send. `remote_plan` is what the provider planned for the REMOTE recipients only (an empty remote list needs no plan).
/// Any refusal refuses the whole send: nothing is delivered to the local ones either (no partial send, no silent split).
pub fn judge(
    local: Vec<String>,
    remote: Vec<String>,
    remote_plan: &EncryptionPlan,
) -> Result<Judgement> {
    if local.is_empty() && remote.is_empty() {
        return Err(Error::Invalid("no recipients".into()));
    }
    let refused: Vec<Refused> = remote
        .iter()
        .filter_map(|r| {
            refusal_of(r, remote_plan).map(|reason| Refused {
                recipient: r.clone(),
                reason,
            })
        })
        .collect();
    if refused.is_empty() {
        Ok(Judgement { local, remote })
    } else {
        Err(Error::SendRefused(refused))
    }
}

fn refusal_of(recipient: &str, plan: &EncryptionPlan) -> Option<Refusal> {
    if !plan.encryption.is_end_to_end() {
        return Some(Refusal::NotEndToEnd(plan.encryption));
    }
    plan.missing_keys
        .iter()
        .any(|k| k == recipient)
        .then_some(Refusal::NoKey)
}
