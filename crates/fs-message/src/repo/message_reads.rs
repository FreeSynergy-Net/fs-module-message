//! `MessengerRepo` as an implementor of the contract's read port.
//!
//! Pattern: Adapter: `MessageReads` of `fs-module-message-contract` over the repo's own paging and message reads.
//! `MessengerRepo` is being retired in favour of a door client; this small file goes with it.

use std::sync::atomic::Ordering;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_module_message_contract::refusal::{ENGINE_CLAIMED, already_held, not_found, unavailable};
use fs_module_message_contract::{EntryCursor, EntryPage, Lease, MessageEntry, MessageReads};
use fs_objects::ObjectId;

use super::handle::MessengerRepo;
use crate::error::Error;
use crate::model::Cursor;

fn refusal_of(error: Error) -> Refusal {
    match error {
        Error::NotFound(id) => not_found(&id.to_string()),
        other => unavailable(&other.to_string()),
    }
}

#[async_trait]
impl MessageReads for MessengerRepo {
    async fn entries(
        &self,
        conversation: ObjectId,
        after: Option<&EntryCursor>,
    ) -> Result<EntryPage, Refusal> {
        let cursor = after.map(|c| Cursor::from_opaque(c.as_str()));
        let page = self
            .inner
            .messages_page(conversation, cursor.as_ref())
            .await
            .map_err(refusal_of)?;
        let mut items = Vec::with_capacity(page.items.len());
        for summary in page.items {
            let id = summary.envelope.id;
            let message = self
                .inner
                .read_message(conversation, id)
                .await
                .map_err(refusal_of)?;
            items.push(MessageEntry {
                message: id,
                sender_kind: summary.sender_kind,
                calls: message.tool_calls,
            });
        }
        let next = page.next.map(|c| EntryCursor::from_opaque(c.as_str()));
        Ok(EntryPage { items, next })
    }

    fn claim(&self) -> Result<Lease, Refusal> {
        if self.inner.engine_claim.swap(true, Ordering::SeqCst) {
            return Err(already_held(ENGINE_CLAIMED));
        }
        let claim = self.inner.engine_claim.clone();
        Ok(Lease::new(move || claim.store(false, Ordering::SeqCst)))
    }
}
