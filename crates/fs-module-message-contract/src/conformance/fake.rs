//! An in-memory implementor of the traits, for the kit's own tests and for consumers' tests.
//!
//! Pattern: Fake (Test Double): keeps messages in a map and refuses like the real one; no storage, no clock.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_objects::ObjectId;

use crate::refusal::{DecisionRefusal, ENGINE_CLAIMED, already_held, not_found};
use crate::{
    EngineGuard, EntryCursor, EntryPage, Lease, MessageEntry, MessageReads, ReportGate, SenderKind,
    SenderLookup, SenderName, ToolCallDecision,
};

/// How many messages a page of the fake holds.
const PAGE: usize = 2;

/// Conversations in memory; the messages of each are newest first.
#[derive(Default)]
pub struct FakeMessages {
    conversations: Mutex<HashMap<ObjectId, Vec<MessageEntry>>>,
    claimed: Arc<AtomicBool>,
}

impl FakeMessages {
    /// Put a conversation with these messages (newest first).
    #[must_use]
    pub fn with_conversation(self, id: ObjectId, entries: Vec<MessageEntry>) -> Self {
        self.conversations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(id, entries);
        self
    }
}

#[async_trait]
impl MessageReads for FakeMessages {
    async fn entries(
        &self,
        conversation: ObjectId,
        after: Option<&EntryCursor>,
    ) -> Result<EntryPage, Refusal> {
        let all = self
            .conversations
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&conversation)
            .cloned()
            .ok_or_else(|| not_found(&conversation.to_string()))?;
        let start = after
            .and_then(|c| c.as_str().parse::<usize>().ok())
            .unwrap_or(0);
        let end = (start + PAGE).min(all.len());
        let next = (end < all.len()).then(|| EntryCursor::from_opaque(end.to_string()));
        Ok(EntryPage {
            items: all[start.min(end)..end].to_vec(),
            next,
        })
    }

    fn claim(&self) -> Result<Lease, Refusal> {
        if self.claimed.swap(true, Ordering::SeqCst) {
            return Err(already_held(ENGINE_CLAIMED));
        }
        let claimed = self.claimed.clone();
        Ok(Lease::new(move || claimed.store(false, Ordering::SeqCst)))
    }
}

/// A guard that refuses every decision and keeps every report shut.
pub struct FakeGuard;

#[async_trait]
impl EngineGuard for FakeGuard {
    async fn decide(&self, _: ObjectId, _: ObjectId, _: ToolCallDecision) -> Result<(), Refusal> {
        Err(DecisionRefusal::Invalid.into())
    }

    async fn stop_conversation(&self, _: ObjectId) -> Result<(), Refusal> {
        Ok(())
    }

    async fn open_for_reports(&self, _: &SenderName) -> ReportGate {
        ReportGate::Shut
    }
}

/// A lookup that knows nobody.
pub struct FakeLookup;

#[async_trait]
impl SenderLookup for FakeLookup {
    async fn sender_kind(&self, _: &SenderName) -> SenderKind {
        SenderKind::Unknown
    }
}
