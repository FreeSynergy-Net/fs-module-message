//! `conversation.add-participant` and `conversation.remove-participant`: who is in a conversation changes only through these two words,
//! so the stay rules (one open stay per person, join time, the right to remove) cannot be skipped.
//!
//! Pattern: Command over the host's unit. Adding: any participant may add a person; the new stay starts now and sees only what is
//! written from now on, unless `shareHistory` says otherwise. Removing: a person may always leave; only the person who started the
//! conversation removes somebody else. A removed person's stay is closed (`leftAt`), never deleted: what they could see before stays theirs.

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use super::conversation_create::{MAX_PARTICIPANTS, person_reference};
use super::member::{caller_person, is_member};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, refuse, time_text, unknown};
use crate::kinds::MEMBERSHIP;

const ADD: &str = "conversation.add-participant";
const REMOVE: &str = "conversation.remove-participant";

/// `conversation.add-participant {id, person, shareHistory?}`.
pub struct AddParticipant {
    kinds: Kinds,
}

/// `conversation.remove-participant {id, person}`.
pub struct RemoveParticipant {
    kinds: Kinds,
}

impl AddParticipant {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl RemoveParticipant {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for AddParticipant {
    fn key(&self) -> &str {
        ADD
    }
}

impl Keyed for RemoveParticipant {
    fn key(&self) -> &str {
        REMOVE
    }
}

fn truthy(text: &str) -> bool {
    matches!(text, "true" | "yes" | "on" | "1")
}

/// The open stays of the conversation: their record, revision and person.
async fn open_stays(
    unit: &HostUnit,
    conversation: &str,
) -> Result<Vec<(String, String, String)>, fs_kernel_interfaces::module::Refusal> {
    let kind = KindName::parse(MEMBERSHIP)
        .map_err(|_| refuse("internal", 500, "Membership is no kind name"))?;
    let stays = unit
        .referencing(&kind, "conversation", conversation, Trashed::Without)
        .await?;
    Ok(stays
        .iter()
        .filter(|stay| {
            stay.stored
                .fields
                .get("leftAt")
                .is_none_or(|v| v.iter().all(String::is_empty))
        })
        .filter_map(|stay| {
            let person = stay.stored.fields.get("person")?.first()?.clone();
            Some((stay.stored.id.clone(), stay.stored.revision.clone(), person))
        })
        .collect())
}

impl Handler<HostUnit> for AddParticipant {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "person", "shareHistory"], &[])?;
            let conversation = given.one("id").ok_or_else(|| bad("`id` is needed"))?;
            let person = given
                .one("person")
                .ok_or_else(|| bad("`person` is needed"))?;
            if !person_reference(person) {
                return Err(bad(format!("`person`: {person:?} is no person reference")));
            }
            let me = caller_person(sent)?;
            if !is_member(unit, &self.kinds.memberships, conversation, &me).await? {
                return Err(not_a_participant(conversation));
            }
            let stays = open_stays(unit, conversation).await?;
            if stays.iter().any(|(_, _, p)| p == person) {
                return Err(bad("that person is already in the conversation"));
            }
            if stays.len() >= MAX_PARTICIPANTS {
                return Err(bad(format!(
                    "at most {MAX_PARTICIPANTS} participants in one conversation"
                )));
            }
            let mut stay = Fields::new();
            stay.insert("conversation".into(), vec![conversation.to_owned()]);
            stay.insert("person".into(), vec![person.to_owned()]);
            stay.insert("joinedAt".into(), vec![time_text(sent.at())?]);
            if given.one("shareHistory").is_some_and(truthy) {
                stay.insert("sharedHistory".into(), vec!["true".into()]);
            }
            let made = unit
                .scoped(&self.kinds.memberships)
                .write(vec![Write::create(stay)])
                .await?;
            let mut done = Applied::default();
            done.record = made.object;
            "participant-added".clone_into(&mut done.text);
            Ok(done)
        })
    }
}

impl Handler<HostUnit> for RemoveParticipant {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "person"], &[])?;
            let conversation = given.one("id").ok_or_else(|| bad("`id` is needed"))?;
            let person = given
                .one("person")
                .ok_or_else(|| bad("`person` is needed"))?;
            let me = caller_person(sent)?;
            if !is_member(unit, &self.kinds.memberships, conversation, &me).await? {
                return Err(not_a_participant(conversation));
            }
            if person != me {
                // only the person who started the conversation removes somebody else
                let started = unit
                    .scoped(&self.kinds.conversations)
                    .get(conversation)
                    .await?
                    .filter(|r| !r.trashed)
                    .ok_or_else(|| unknown("conversation", conversation))?;
                let creator = started
                    .fields
                    .get("createdBy")
                    .and_then(|v| v.first())
                    .map_or("", String::as_str);
                if creator != me {
                    return Err(refuse(
                        "forbidden",
                        403,
                        "only the person who started the conversation removes somebody else",
                    ));
                }
            }
            let stays = open_stays(unit, conversation).await?;
            let (id, revision, _) = stays
                .into_iter()
                .find(|(_, _, p)| p == person)
                .ok_or_else(|| bad("that person is not in the conversation"))?;
            let mut closed = Fields::new();
            closed.insert("leftAt".into(), vec![time_text(sent.at())?]);
            unit.scoped(&self.kinds.memberships)
                .write(vec![Write::on(&id, &revision, WriteKind::Update(closed))])
                .await?;
            let mut done = Applied::default();
            done.record = id;
            "participant-removed".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
