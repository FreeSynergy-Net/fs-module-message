//! `conversation.create`: a conversation with its participants, in ONE write (the conversation and every membership, or nothing).
//!
//! Pattern: Command over the host's unit. The caller is always a participant and the creator; the participants are persons given by
//! reference (`with`, repeatable), each once. A conversation with the caller alone is allowed (notes to oneself). The reference of a
//! person is checked for its shape here; that the person exists on this installation is the person directory's answer (card).

use fs_kernel_interfaces::module::{Applied, Refusal};
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use super::member::caller_person;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, time_text};

const KEY: &str = "conversation.create";
/// The most participants one conversation is made with in slice 1.
pub const MAX_PARTICIPANTS: usize = 50;

/// `conversation.create {with..., title?}`.
pub struct ConversationCreate {
    kinds: Kinds,
}

impl ConversationCreate {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for ConversationCreate {
    fn key(&self) -> &str {
        KEY
    }
}

/// A person reference as the sheet holds it: `urn:uuid:<uuid>`.
pub(super) fn person_reference(text: &str) -> bool {
    text.strip_prefix("urn:uuid:")
        .is_some_and(|id| id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
}

/// The conversation of `creator` with `people` (the creator first, each once): the conversation and then every stay of the memberships.
/// A conversation whose memberships could not be written is put in the trash again at once (it has no member, so nobody sees it either
/// way); when even that is refused the answer is still the refusal of the memberships and nothing is retried. Shared by
/// `conversation.create` and `message.send-many`, so the two make a conversation the same way.
pub(super) async fn make_conversation(
    unit: &HostUnit,
    kinds: &Kinds,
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
    let made = unit
        .scoped(&kinds.conversations)
        .write(vec![Write::create(conversation)])
        .await?;
    let id = made.object;
    let memberships: Vec<Write> = people
        .into_iter()
        .map(|person| {
            let mut stay = Fields::new();
            stay.insert("conversation".into(), vec![id.clone()]);
            stay.insert("person".into(), vec![person]);
            stay.insert("joinedAt".into(), vec![now.to_owned()]);
            Write::create(stay)
        })
        .collect();
    if let Err(why) = unit.scoped(&kinds.memberships).write(memberships).await {
        withdraw(unit, kinds, &id).await;
        return Err(why);
    }
    Ok(id)
}

/// Puts a conversation that was made without its memberships into the trash; a refusal here is not retried and not reported (the
/// conversation has no member, so the sight rule shows it to nobody).
async fn withdraw(unit: &HostUnit, kinds: &Kinds, id: &str) {
    let scoped = unit.scoped(&kinds.conversations);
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

impl Handler<HostUnit> for ConversationCreate {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["title"], &["with"])?;
            let me = caller_person(sent)?;
            let mut people: Vec<String> = vec![me.clone()];
            for text in given.all("with") {
                if !person_reference(text) {
                    return Err(bad(format!("`with`: {text:?} is no person reference")));
                }
                if people.iter().any(|p| p == text) {
                    continue;
                }
                people.push(text.to_owned());
            }
            if people.len() > MAX_PARTICIPANTS {
                return Err(bad(format!(
                    "at most {MAX_PARTICIPANTS} participants in one conversation"
                )));
            }
            let id = make_conversation(
                unit,
                &self.kinds,
                &me,
                people,
                given.one("title"),
                &time_text(sent.at())?,
            )
            .await?;
            let mut done = Applied::default();
            done.record = id;
            "conversation-created".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
