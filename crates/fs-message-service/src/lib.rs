//! `fs-message-service`: the message module as a process of its own. The generic object host serves the sheet of the module; this
//! crate only hands it the natives (the words the sheet cannot say and the two computed forms).
//!
//! Pattern: Strategy (`MessageNatives` is the `NativeSource` of the module) over the generic host: nothing of the host is copied, the
//! host keeps the secret floor, the rights rule, the declaration and the start check.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

use fs_message_natives::{ConversationList, Kinds, Thread, WORDS, handlers};
use fs_object_host::{HostedKind, NativeParts, NativeSource, NativeWord};

/// The module name the host serves.
pub const MODULE: &str = "message";

/// The natives of the message module, handed to `HostService::with_natives`.
pub struct MessageNatives;

impl NativeSource for MessageNatives {
    /// # Panics
    /// When the sheet has not the four kinds of the module: the host is then started over the wrong sheet and must not run.
    fn parts(&self, kinds: &[HostedKind]) -> NativeParts {
        let kinds = Kinds::of(kinds).expect("the sheet of the message module has its four kinds");
        NativeParts::none()
            .with_handlers(handlers(&kinds))
            .with_pages(vec![Box::new(ConversationList), Box::new(Thread)])
            .with_words(
                WORDS
                    .iter()
                    .map(|(key, object, activity)| NativeWord::new(key, object, activity))
                    .collect(),
            )
    }
}
