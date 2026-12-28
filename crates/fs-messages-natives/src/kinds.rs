//! The five kinds of the sheet as the natives need them: found by their key once, at start.
//!
//! Pattern: Registry (the kinds are looked up by key once and handed to every word).

use fs_kernel_interfaces::module::Refusal;
use fs_object_host::HostedKind;
use fs_record_words::ResolvedKind;

use crate::errors::refuse;

/// The commands of the module as the generated catalog says them (`catalog/commands.json`, made from `commands.toml`).
pub const COMMANDS: &str = include_str!("../../../catalog/commands.json");

pub(crate) const CONVERSATION: &str = "Conversation";
pub(crate) const MEMBERSHIP: &str = "Membership";
pub(crate) const MESSAGE: &str = "Message";
pub(crate) const READ_MARK: &str = "ReadMark";

/// The resolved kinds of the module, by what they are.
#[derive(Clone)]
pub struct Kinds {
    pub(crate) conversation: ResolvedKind,
    pub(crate) membership: ResolvedKind,
    pub(crate) message: ResolvedKind,
    pub(crate) read_mark: ResolvedKind,
    pub(crate) draft: ResolvedKind,
}

impl Kinds {
    /// The kinds out of what the host serves (`JsonSheet::kinds`), found by their kind key.
    ///
    /// # Errors
    /// A refusal that names the kind the sheet does not serve.
    pub fn of(hosted: &[HostedKind]) -> Result<Self, Refusal> {
        let find = |key: &str| {
            hosted
                .iter()
                .find(|h| h.key == key)
                .map(|h| (*h.kind).clone())
                .ok_or_else(|| refuse("internal", 500, format!("the sheet has no kind {key}")))
        };
        Ok(Self {
            conversation: find("conversation")?,
            membership: find("membership")?,
            message: find("message")?,
            read_mark: find("read-mark")?,
            draft: find("draft")?,
        })
    }
}
