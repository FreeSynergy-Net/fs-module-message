//! The computed form of the drafts: the drafts of the reader, the newest text first as the host lists them, optionally of one conversation.
//!
//! Pattern: Strategy (a [`PageSource`] over the host's reader-bound unit): the host shows a draft to the person it is for only, so the
//! page holds nobody else's. Each row carries the revision (`seen`) the person names when they edit or send the draft.

use async_trait::async_trait;
use fs_kernel_interfaces::module::{Page, PageQuery, RecordView, Refusal, Value};
use fs_object_host::{HostUnit, PageSource};

use crate::pages::{every, field, paged};

/// The form of the drafts (the scope is empty, or one conversation).
pub const FORM_DRAFTS: &str = "drafts@1.0.0";

const DRAFT: &str = "Draft";

/// The drafts of the reader.
pub struct Drafts;

#[async_trait(?Send)]
impl PageSource for Drafts {
    fn form(&self) -> &str {
        FORM_DRAFTS
    }

    async fn page(&self, unit: &HostUnit, q: &PageQuery) -> Result<Page, Refusal> {
        let rows = every(unit, DRAFT)
            .await?
            .into_iter()
            .filter(|d| !d.stored.trashed)
            .filter(|d| q.scope.is_empty() || field(d, "conversation") == Some(q.scope.as_str()))
            .map(|d| {
                let mut view = RecordView::default();
                view.id.clone_from(&d.stored.id);
                view.values = vec![
                    Value::new("id", &d.stored.id),
                    Value::new("conversation", field(&d, "conversation").unwrap_or("")),
                    Value::new("body", field(&d, "body").unwrap_or("")),
                    Value::new("aiWritten", field(&d, "aiWritten").unwrap_or("false")),
                    Value::new("seen", &d.stored.revision),
                ];
                view
            })
            .collect();
        paged(rows, q)
    }
}
