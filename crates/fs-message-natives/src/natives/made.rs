//! Making a conversation with its stays: the conversation, then every membership, and the conversation back into the trash when the
//! memberships are refused.
//!
//! Pattern: Ports and Adapters (`ConversationStore` is the port of the three writes; `HostStore` is the adapter over the host's unit; a row
//! of the tests puts a store that refuses the memberships in its place). Shared by `conversation.create` and `message.send-many`, so the two
//! make a conversation the same way.

use fs_kernel_interfaces::module::Refusal;
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use crate::Kinds;
use crate::errors::refuse;

/// A conversation that was made and then could not get its memberships, and could not be put into the trash either: it stays in the store
/// without a member (nobody sees it), and the cause is kept so the owner can find it.
#[derive(Clone, Debug)]
#[allow(
    dead_code,
    reason = "kept in memory until the object host has an owner log port; the rows of the test kit read it"
)]
pub struct Leftover {
    /// The id of the conversation that stays.
    pub conversation: String,
    /// Why the trash was refused.
    pub cause: Refusal,
}

/// Why a conversation was not made: the refusal the caller reads, and the leftover when the clean-up failed too.
#[derive(Clone, Debug)]
pub struct Failed {
    /// The refusal of the conversation or of the memberships.
    pub refusal: Refusal,
    /// Set when the made conversation could not be put into the trash again.
    pub leftover: Option<Leftover>,
}

impl From<Refusal> for Failed {
    fn from(refusal: Refusal) -> Self {
        Self {
            refusal,
            leftover: None,
        }
    }
}

/// The three writes under a new conversation.
pub trait ConversationStore {
    /// Writes the conversation; answers its id.
    ///
    /// # Errors
    /// The refusal of the store.
    fn create_conversation(
        &self,
        fields: Fields,
    ) -> impl std::future::Future<Output = Result<String, Refusal>>;

    /// Writes every stay of the memberships in ONE batch (all or none).
    ///
    /// # Errors
    /// The refusal of the store.
    fn create_stays(
        &self,
        stays: Vec<Fields>,
    ) -> impl std::future::Future<Output = Result<(), Refusal>>;

    /// Puts the conversation `id` into the trash (nothing is retried).
    ///
    /// # Errors
    /// The refusal of the store, or that the conversation cannot be read.
    fn trash_conversation(
        &self,
        id: &str,
    ) -> impl std::future::Future<Output = Result<(), Refusal>>;
}

/// The store of the host: the writes go through the unit of the caller, scoped to the kinds of the sheet.
pub(crate) struct HostStore<'a> {
    unit: &'a HostUnit,
    kinds: &'a Kinds,
}

impl ConversationStore for HostStore<'_> {
    async fn create_conversation(&self, fields: Fields) -> Result<String, Refusal> {
        let made = self
            .unit
            .scoped(&self.kinds.conversations)
            .write(vec![Write::create(fields)])
            .await?;
        Ok(made.object)
    }

    async fn create_stays(&self, stays: Vec<Fields>) -> Result<(), Refusal> {
        self.unit
            .scoped(&self.kinds.memberships)
            .write(stays.into_iter().map(Write::create).collect())
            .await?;
        Ok(())
    }

    async fn trash_conversation(&self, id: &str) -> Result<(), Refusal> {
        let scoped = self.unit.scoped(&self.kinds.conversations);
        let stored = scoped
            .get(id)
            .await?
            .ok_or_else(|| refuse("unknown-record", 404, format!("no conversation {id}")))?;
        scoped
            .write(vec![Write::on(
                id,
                &stored.revision,
                WriteKind::Trash(true),
            )])
            .await?;
        Ok(())
    }
}

/// The conversation of `creator` with `people` (the creator first, each once) through `store`: the conversation and then every stay of the
/// memberships. A conversation whose memberships could not be written is put in the trash again at once (it has no member, so nobody sees
/// it either way); when even that is refused the answer is still the refusal of the memberships, the leftover is named in [`Failed`], and
/// nothing is retried.
///
/// # Errors
/// [`Failed`]: the refusal of the store for the conversation, or for the memberships (the conversation is then in the trash again).
pub async fn make_through<S: ConversationStore>(
    store: &S,
    creator: &str,
    people: Vec<String>,
    title: Option<&str>,
    now: &str,
) -> Result<String, Failed> {
    let mut conversation = Fields::new();
    if let Some(title) = title {
        conversation.insert("title".into(), vec![title.to_owned()]);
    }
    conversation.insert("form".into(), vec!["chat".into()]);
    conversation.insert("createdBy".into(), vec![creator.to_owned()]);
    let id = store.create_conversation(conversation).await?;
    let stays: Vec<Fields> = people
        .into_iter()
        .map(|person| {
            let mut stay = Fields::new();
            stay.insert("conversation".into(), vec![id.clone()]);
            stay.insert("person".into(), vec![person]);
            stay.insert("joinedAt".into(), vec![now.to_owned()]);
            stay
        })
        .collect();
    if let Err(refusal) = store.create_stays(stays).await {
        let leftover = store
            .trash_conversation(&id)
            .await
            .err()
            .map(|cause| Leftover {
                conversation: id.clone(),
                cause,
            });
        return Err(Failed { refusal, leftover });
    }
    Ok(id)
}

/// [`make_through`] over the host's unit.
///
/// # Errors
/// As [`make_through`].
pub(crate) async fn make_conversation(
    unit: &HostUnit,
    kinds: &Kinds,
    creator: &str,
    people: Vec<String>,
    title: Option<&str>,
    now: &str,
) -> Result<String, Failed> {
    make_through(&HostStore { unit, kinds }, creator, people, title, now).await
}
