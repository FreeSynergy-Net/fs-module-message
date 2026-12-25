//! `conversation.add-participant` and `conversation.remove-participant`: who is in a conversation changes only through these two words,
//! so the stay rules (one open stay per person, join time, the right to remove) cannot be skipped.
//!
//! Pattern: Command over the host's unit. Adding: any participant may add a person; the new stay starts now and sees only what is
//! written from now on, unless `shareHistory` says otherwise. Removing: a person may always leave; only the person who started the
//! conversation removes somebody else. A removed person's stay is closed (`leftAt`), never deleted: what they could see before stays theirs.

use fs_kernel_interfaces::module::Applied;
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use super::conversation_create::{MAX_PARTICIPANTS, person_reference};
use super::member::{caller_person, is_member};
use super::stays::{any_narrower, has_stayed, open_stays, race_close, settle, starter};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, refuse, time_text, unknown};
use crate::guard::Guard;

const ADD: &str = "conversation.add-participant";
const REMOVE: &str = "conversation.remove-participant";

/// `conversation.add-participant {id, person, shareHistory?}`.
pub struct AddParticipant {
    kinds: Kinds,
    guard: Guard,
}

/// `conversation.remove-participant {id, person}`.
pub struct RemoveParticipant {
    kinds: Kinds,
}

impl AddParticipant {
    /// The word over the kinds of the sheet; the added person is asked of `guard` (nobody who blocks the caller, nobody the caller blocked).
    #[must_use]
    pub fn over(kinds: Kinds, guard: Guard) -> Self {
        Self { kinds, guard }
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

/// `shareHistory` is a strict flag: `true` or `false`, nothing else.
fn flag(text: &str) -> Result<bool, fs_kernel_interfaces::module::Refusal> {
    match text {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(bad(format!(
            "`shareHistory` is `true` or `false`, not {other:?}"
        ))),
    }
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
            if stays.iter().any(|s| s.person == person) {
                return Err(bad("that person is already in the conversation"));
            }
            if stays.len() >= MAX_PARTICIPANTS {
                return Err(bad(format!(
                    "at most {MAX_PARTICIPANTS} participants in one conversation"
                )));
            }
            // a note to oneself plus an add is a new talk of two: the guard answers for every add, not only when two remain (fail closed)
            self.guard.allow_all(&me, &[person.to_owned()]).await?;
            let mut stay = Fields::new();
            stay.insert("conversation".into(), vec![conversation.to_owned()]);
            stay.insert("person".into(), vec![person.to_owned()]);
            let joined = time_text(sent.at())?;
            stay.insert("joinedAt".into(), vec![joined.clone()]);
            if given.one("shareHistory").map(flag).transpose()? == Some(true) {
                // shared history is the right of a FIRST stay only: after a gap the host's sight rule would show the gap and what the
                // person never had a right to (the rule of `Visibility` gives history before the first join only)
                if has_stayed(unit, conversation, person).await? {
                    return Err(bad(
                        "`shareHistory` is only for the first stay of a person in a conversation",
                    ));
                }
                stay.insert("sharedHistory".into(), vec!["true".into()]);
            }
            unit.scoped(&self.kinds.memberships)
                .write(vec![Write::create(stay)])
                .await?;
            // two adds at once may both have passed the check above: every extra open stay of this person is closed, the one with the
            // smallest record id stays, so both racers agree on the survivor
            let survivor = settle(unit, &self.kinds, conversation, person, &joined).await?;
            // two adds of DIFFERENT persons at once may both have passed the cap: the count is checked again after the write, and an
            // add that finds the conversation over the cap closes its own stay (both racers may step back: nobody is over the cap)
            let after = open_stays(unit, conversation).await?;
            if after.len() > MAX_PARTICIPANTS {
                if let Some(mine) = after.iter().find(|s| s.id == survivor) {
                    unit.scoped(&self.kinds.memberships)
                        .write(vec![Write::on(
                            &mine.id,
                            &mine.revision,
                            WriteKind::Update(race_close(&joined)),
                        )])
                        .await?;
                }
                return Err(bad(format!(
                    "at most {MAX_PARTICIPANTS} participants in one conversation"
                )));
            }
            let mut done = Applied::default();
            done.record = survivor;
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
            let stays = open_stays(unit, conversation).await?;
            if person != me {
                // only the starter removes somebody else: the person who started the conversation while they are in it, else the
                // participant who joined first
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
                if starter(&stays, creator) != Some(me.as_str()) {
                    return Err(refuse(
                        "forbidden",
                        403,
                        "only the person who started the conversation (or, when they have left, the one who joined first) removes somebody else",
                    ));
                }
            }
            let stays: Vec<_> = stays.into_iter().filter(|s| s.person == person).collect();
            if stays.is_empty() {
                return Err(bad("that person is not in the conversation"));
            }
            // EVERY open stay of the person is closed, so no stay is left that still shows them what is written next. Unsettled race
            // duplicates (all but the one with the smallest id, the survivor of `settle`) are closed as a RACE closes them, so a shared
            // duplicate keeps no history up to its end.
            let now = time_text(sent.at())?;
            let mut stays = stays;
            stays.sort_by(|a, b| a.id.cmp(&b.id));
            // a survivor that is shared while a duplicate is narrower ends narrow too (as `settle` would have made it)
            let narrow = any_narrower(&stays);
            let closes: Vec<Write> = stays
                .iter()
                .enumerate()
                .map(|(index, stay)| {
                    let closed = if index == 0 && !narrow {
                        let mut plain = Fields::new();
                        plain.insert("leftAt".into(), vec![now.clone()]);
                        plain
                    } else {
                        race_close(&now)
                    };
                    Write::on(&stay.id, &stay.revision, WriteKind::Update(closed))
                })
                .collect();
            unit.scoped(&self.kinds.memberships).write(closes).await?;
            let id = stays[0].id.clone();
            let mut done = Applied::default();
            done.record = id;
            "participant-removed".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
