//! `conversation.create`: a conversation with its participants, in ONE write (the conversation and every membership, or nothing).
//!
//! Pattern: Command over the host's unit. The caller is always a participant and the creator; the participants are persons given by
//! reference (`with`, repeatable), each once. A conversation with the caller alone is allowed (notes to oneself). The reference of a
//! person is checked for its shape here; that the person exists on this installation is the person directory's answer (card).

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write};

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
            let now = time_text(sent.at())?;
            let mut conversation = Fields::new();
            if let Some(title) = given.one("title") {
                conversation.insert("title".into(), vec![title.to_owned()]);
            }
            conversation.insert("form".into(), vec!["chat".into()]);
            conversation.insert("createdBy".into(), vec![me]);
            let made = unit
                .scoped(&self.kinds.conversations)
                .write(vec![Write::create(conversation)])
                .await?;
            let id = made.object;
            let memberships: Vec<Write> = people
                .into_iter()
                .map(|person| {
                    let mut stay = Fields::new();
                    stay.insert("conversation".into(), vec![id.clone()]);
                    stay.insert("person".into(), vec![person]);
                    stay.insert("joinedAt".into(), vec![now.clone()]);
                    Write::create(stay)
                })
                .collect();
            unit.scoped(&self.kinds.memberships)
                .write(memberships)
                .await?;
            let mut done = Applied::default();
            done.record = id;
            "conversation-created".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
