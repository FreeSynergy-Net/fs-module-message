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

    /// Puts the conversation `id` into the trash; a refusal is not reported (nothing is retried).
    fn trash_conversation(&self, id: &str) -> impl std::future::Future<Output = ()>;
}

/// The store of the host: the writes go through the unit of the caller, scoped to the kinds of the sheet.
pub struct HostStore<'a> {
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

    async fn trash_conversation(&self, id: &str) {
        let scoped = self.unit.scoped(&self.kinds.conversations);
        if let Ok(Some(stored)) = scoped.get(id).await {
            drop(
                scoped
                    .write(vec![Write::on(
                        id,
                        &stored.revision,
                        WriteKind::Trash(true),
                    )])
                    .await,
            );
        }
    }
}

/// The conversation of `creator` with `people` (the creator first, each once) through `store`: the conversation and then every stay of the
/// memberships. A conversation whose memberships could not be written is put in the trash again at once (it has no member, so nobody sees
/// it either way); when even that is refused the answer is still the refusal of the memberships and nothing is retried.
///
/// # Errors
/// The refusal of the store for the conversation, or for the memberships (the conversation is then in the trash again).
pub async fn make_through<S: ConversationStore>(
    store: &S,
    creator: &str,
    people: Vec<String>,
    title: Option<&str>,
    now: &str,
) -> Result<String, Refusal> {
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
    if let Err(why) = store.create_stays(stays).await {
        store.trash_conversation(&id).await;
        return Err(why);
    }
    Ok(id)
}

/// [`make_through`] over the host's unit.
///
/// # Errors
/// As [`make_through`].
pub async fn make_conversation(
    unit: &HostUnit,
    kinds: &Kinds,
    creator: &str,
    people: Vec<String>,
    title: Option<&str>,
    now: &str,
) -> Result<String, Refusal> {
    make_through(&HostStore { unit, kinds }, creator, people, title, now).await
}
