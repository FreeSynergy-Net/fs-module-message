//! `MessengerRepo` as an implementor of the contract's read port.
//!
//! Pattern: Adapter: `MessageReads` of `fs-module-messages-contract` over the repo's own paging and message reads.
//! `MessengerRepo` is being retired in favour of a door client; this small file goes with it.

use std::sync::atomic::Ordering;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_module_messages_contract::refusal::{ENGINE_CLAIMED, already_held, not_found, unavailable};
use fs_module_messages_contract::{EntryCursor, EntryPage, Lease, MessageEntry, MessageReads};
use fs_objects::ObjectId;

use super::guard_writes::UNAVAILABLE_CODE;
use super::handle::MessengerRepo;
use crate::error::Error;
use crate::model::Cursor;

fn refusal_of(error: &Error) -> Refusal {
    match error {
        Error::NotFound(id) => not_found(&id.to_string()),
        other => {
            eprintln!("fs-messages: a read failed: {other}");
            unavailable(UNAVAILABLE_CODE)
        }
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
            .map_err(|e| refusal_of(&e))?;
        let mut items = Vec::with_capacity(page.items.len());
        for summary in page.items {
            let id = summary.envelope.id;
            let message = self
                .inner
                .read_message(conversation, id)
                .await
                .map_err(|e| refusal_of(&e))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A failure of the module that is not "not found" goes to the guard by the code, never with the module's own error text
    /// (a wrong version would put the store's or the JSON reader's words into the refusal).
    #[test]
    fn a_module_failure_is_told_by_the_code_and_never_by_its_own_text() {
        let own_text = serde_json::from_str::<u8>("not json").unwrap_err();
        let words = own_text.to_string();
        let refusal = refusal_of(&Error::Json(own_text));
        assert_eq!(refusal.detail(), UNAVAILABLE_CODE);
        assert!(
            !refusal.detail().contains(&words),
            "the module's error text must not reach the guard"
        );
    }
}
