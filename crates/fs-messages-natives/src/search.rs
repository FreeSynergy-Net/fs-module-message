//! The computed form of the search: the messages the reader sees whose text holds the words asked for, the newest first.
//!
//! Pattern: Strategy (a [`PageSource`] over the host's reader-bound unit): every message is read through the unit, so a message of a
//! conversation the reader is not in is not there and cannot be found; nothing is indexed or stored for the search, it is matched when the
//! page is asked. Tokenised full text is a gap of the object layer; until it is there the match is a case-blind substring.

use async_trait::async_trait;
use fs_kernel_interfaces::module::{Page, PageQuery, RecordView, Refusal, Value};
use fs_object_host::{HostUnit, PageSource};

use crate::errors::bad;
use crate::kinds::MESSAGE;
use crate::pages::{every, field, paged, read_by_reader, sent_of};

/// The form of the search (the scope is the text to find).
pub const FORM_SEARCH: &str = "search@1.0.0";

/// The most characters of the text to find (a longer text is a mistake of the caller, not a search).
const TEXT_MAX: usize = 200;

/// The messages the reader sees that hold the text of the scope, the newest first.
pub struct Search;

#[async_trait(?Send)]
impl PageSource for Search {
    fn form(&self) -> &str {
        FORM_SEARCH
    }

    async fn page(&self, unit: &HostUnit, q: &PageQuery) -> Result<Page, Refusal> {
        let text = q.scope.trim().to_lowercase();
        if text.is_empty() {
            return Err(bad("the search needs the text to find as its scope"));
        }
        if text.chars().count() > TEXT_MAX {
            return Err(bad("the text to find is too long"));
        }
        let read = read_by_reader(unit).await?;
        let mut found: Vec<_> = every(unit, MESSAGE)
            .await?
            .into_iter()
            .filter(|m| !m.stored.trashed)
            .filter(|m| field(m, "body").is_some_and(|b| b.to_lowercase().contains(&text)))
            .collect();
        found.sort_by(|a, b| sent_of(b).cmp(sent_of(a)));
        let rows = found
            .iter()
            .map(|m| {
                let mut view = RecordView::default();
                view.id.clone_from(&m.stored.id);
                view.values = vec![
                    Value::new("id", &m.stored.id),
                    Value::new("conversation", field(m, "context").unwrap_or("")),
                    Value::new("author", field(m, "author").unwrap_or("")),
                    Value::new("body", field(m, "body").unwrap_or("")),
                    Value::new("sent", sent_of(m)),
                    Value::new(
                        "read",
                        if read.contains(&m.stored.id) {
                            "true"
                        } else {
                            "false"
                        },
                    ),
                ];
                view
            })
            .collect();
        paged(rows, q)
    }
}
