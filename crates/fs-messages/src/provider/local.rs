//! [`LocalProvider`]: a provider that keeps everything in memory.
//!
//! Pattern: Fake (Test Double) kept as a public type: conversations and sends can be shown and tested without mail or Matrix.
//! It records what it was asked to send, hands out the batches it was given (once each), plans encryption by the keys it was
//! told, and can be told to fail. It is no transport: nothing leaves the process.

use std::collections::VecDeque;
use std::sync::Mutex;

use async_trait::async_trait;
use fs_kernel_interfaces::Capabilities;

use super::{FetchBatch, Outgoing, Provider, ProviderCursor, SendReceipt};
use crate::error::{Error, Result};
use crate::model::{Encryption, EncryptionPlan, ExternalId};

/// A provider that lives in memory.
pub struct LocalProvider {
    encryption: Encryption,
    keys: Vec<String>,
    sent: Mutex<Vec<Outgoing>>,
    batches: Mutex<VecDeque<FetchBatch>>,
    failing: Mutex<bool>,
}

impl LocalProvider {
    /// A provider that offers `encryption` to the addresses in `keys` and to nobody else.
    #[must_use]
    pub fn new(encryption: Encryption, keys: &[&str]) -> Self {
        Self {
            encryption,
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            sent: Mutex::new(Vec::new()),
            batches: Mutex::new(VecDeque::new()),
            failing: Mutex::new(false),
        }
    }

    /// Put a batch in line for the next `fetch`.
    pub fn queue(&self, batch: FetchBatch) {
        lock(&self.batches).push_back(batch);
    }

    /// What it was asked to send, in order.
    #[must_use]
    pub fn sent(&self) -> Vec<Outgoing> {
        lock(&self.sent).clone()
    }

    /// How many messages it was asked to send.
    #[must_use]
    pub fn sent_count(&self) -> usize {
        lock(&self.sent).len()
    }

    /// From now on every send fails (`true`) or works again (`false`).
    pub fn fail_sends(&self, failing: bool) {
        *lock(&self.failing) = failing;
    }

    /// Whether sends fail now.
    #[must_use]
    pub fn is_failing(&self) -> bool {
        *lock(&self.failing)
    }
}

/// A poisoned lock still holds its value: a test double never panics because another thread did.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[async_trait]
impl Provider for LocalProvider {
    fn kind(&self) -> Result<String> {
        Ok("local".into())
    }

    fn capabilities(&self) -> Capabilities {
        let mut c = Capabilities::new("local");
        c.supported("encryption.plan");
        c
    }

    async fn fetch(&self, _since: Option<&ProviderCursor>) -> Result<FetchBatch> {
        Ok(lock(&self.batches).pop_front().unwrap_or_default())
    }

    async fn send(&self, message: &Outgoing) -> Result<SendReceipt> {
        if self.is_failing() {
            return Err(Error::Provider("the local line is down".into()));
        }
        let mut sent = lock(&self.sent);
        sent.push(message.clone());
        Ok(SendReceipt {
            aliases: vec![ExternalId::new("uid", format!("local-{}", sent.len()))],
            conversation: None,
            encryption: self.encryption,
        })
    }

    async fn encryption_plan(&self, recipients: &[String]) -> Result<EncryptionPlan> {
        Ok(EncryptionPlan {
            encryption: self.encryption,
            missing_keys: recipients
                .iter()
                .filter(|r| !self.keys.contains(r))
                .cloned()
                .collect(),
        })
    }
}
