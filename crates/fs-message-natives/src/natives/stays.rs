//! The open stays of a conversation and the settling of a racing add.
//!
//! Pattern: Repository (a read over the host's unit) with one compensating step: two adds at once may both pass their check, so the
//! add ends by closing every open stay of the person but one; both racers agree on the survivor (the smallest record id).

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::KindName;
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use crate::Kinds;
use crate::errors::refuse;
use crate::kinds::MEMBERSHIP;

/// One open stay of one person in a conversation.
pub(super) struct Stay {
    pub(super) id: String,
    pub(super) revision: String,
    pub(super) person: String,
    pub(super) joined: String,
    /// The stay shows the person what was written before they joined.
    pub(super) shared: bool,
}

/// The open stays of the conversation.
pub(super) async fn open_stays(unit: &HostUnit, conversation: &str) -> Result<Vec<Stay>, Refusal> {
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
            let f = &stay.stored.fields;
            Some(Stay {
                id: stay.stored.id.clone(),
                revision: stay.stored.revision.clone(),
                person: f.get("person")?.first()?.clone(),
                joined: f.get("joinedAt")?.first()?.clone(),
                shared: f
                    .get("sharedHistory")
                    .is_some_and(|v| v.first().is_some_and(|t| t == "true")),
            })
        })
        .collect())
}

/// Whether `person` has EVER had a stay in the conversation, open or closed. The host's sight rule gives a stay with `sharedHistory`
/// everything up to its end (`at >= joinedAt OR sharedHistory`), while the module's own rule (`Visibility`) gives history only before the
/// FIRST join; so a shared stay is allowed only as the first one, never after a gap.
pub(super) async fn has_stayed(
    unit: &HostUnit,
    conversation: &str,
    person: &str,
) -> Result<bool, Refusal> {
    let kind = KindName::parse(MEMBERSHIP)
        .map_err(|_| refuse("internal", 500, "Membership is no kind name"))?;
    // the trash counts too (fail closed): a stay that was put in the trash is still a stay the person had
    let stays = unit
        .referencing(&kind, "conversation", conversation, Trashed::With)
        .await?;
    Ok(stays.iter().any(|stay| {
        stay.stored
            .fields
            .get("person")
            .is_some_and(|v| v.iter().any(|p| p == person))
    }))
}

/// The values of a stay that a RACE closes (a duplicate that lost, or the own stay of an add that stepped back): it ends now and it
/// never shows history, so the sight rule (`sent >= joinedAt OR sharedHistory`, `sent < leftAt`) cannot leak what came before.
pub(super) fn race_close(now: &str) -> Fields {
    let mut closed = Fields::new();
    closed.insert("leftAt".into(), vec![now.to_owned()]);
    closed.insert("sharedHistory".into(), vec!["false".into()]);
    closed
}

/// The person who may remove others: the one who started the conversation while they are in it, else the open participant who
/// joined first (ties: the smaller record id), so a conversation never ends up with nobody who can remove.
pub(super) fn starter<'a>(stays: &'a [Stay], created_by: &str) -> Option<&'a str> {
    if stays.iter().any(|s| s.person == created_by) {
        return stays
            .iter()
            .find(|s| s.person == created_by)
            .map(|s| s.person.as_str());
    }
    stays
        .iter()
        .min_by(|a, b| (&a.joined, &a.id).cmp(&(&b.joined, &b.id)))
        .map(|s| s.person.as_str())
}

/// Whether any of these open stays of one person is narrower than the rest, so the survivor must not stay wider ("false wins"):
/// one rule for the settle after an add and for a remove that comes first.
pub(super) fn any_narrower(stays: &[Stay]) -> bool {
    stays.iter().any(|s| !s.shared)
}

/// After an add: close every open stay of `person` but the one with the smallest id; the survivor is never wider than the stricter
/// of the racing adds (`shareHistory` false wins). Answers the id of the stay that stays open; a stay that a concurrent remove closed
/// is a clash, never an empty answer.
pub(super) async fn settle(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    person: &str,
    now: &str,
) -> Result<String, Refusal> {
    let mut mine: Vec<Stay> = open_stays(unit, conversation)
        .await?
        .into_iter()
        .filter(|s| s.person == person)
        .collect();
    mine.sort_by(|a, b| a.id.cmp(&b.id));
    let Some(keep) = mine.first() else {
        return Err(refuse(
            "conflict",
            409,
            "the new stay was closed by a concurrent remove; ask again",
        ));
    };
    let (keep_id, keep_revision, keep_shared) =
        (keep.id.clone(), keep.revision.clone(), keep.shared);
    let any_narrower = any_narrower(&mine);
    for stay in mine.iter().skip(1) {
        let write = Write::on(&stay.id, &stay.revision, WriteKind::Update(race_close(now)));
        match unit.scoped(&kinds.memberships).write(vec![write]).await {
            Ok(_) => {}
            // the other racer closed the same stay first: the same end
            Err(why) if why.clash().is_some() => {}
            Err(why) => return Err(why),
        }
    }
    if keep_shared && any_narrower {
        narrow(unit, kinds, conversation, &keep_id, keep_revision).await?;
    }
    Ok(keep_id)
}

/// Write `sharedHistory = false` on the surviving stay. A clash means another writer touched the stay: it is read again and narrowed
/// again while it is still shared (twice at most), never taken as done without looking.
async fn narrow(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    id: &str,
    mut revision: String,
) -> Result<(), Refusal> {
    for _ in 0..2 {
        let mut narrower = Fields::new();
        narrower.insert("sharedHistory".into(), vec!["false".into()]);
        let write = Write::on(id, &revision, WriteKind::Update(narrower));
        match unit.scoped(&kinds.memberships).write(vec![write]).await {
            Ok(_) => return Ok(()),
            Err(why) if why.clash().is_some() => {
                let again = open_stays(unit, conversation)
                    .await?
                    .into_iter()
                    .find(|s| s.id == id);
                match again {
                    // closed meanwhile, or already narrow: nothing is left to narrow
                    None => return Ok(()),
                    Some(stay) if !stay.shared => return Ok(()),
                    Some(stay) => revision = stay.revision,
                }
            }
            Err(why) => return Err(why),
        }
    }
    Err(refuse(
        "conflict",
        409,
        "the stay kept changing while its history was narrowed; ask again",
    ))
}

#[cfg(test)]
mod tests {
    use super::{Stay, race_close, starter};

    fn stay(id: &str, person: &str, joined: &str) -> Stay {
        Stay {
            id: id.into(),
            revision: "r".into(),
            person: person.into(),
            joined: joined.into(),
            shared: false,
        }
    }

    #[test]
    fn the_creator_is_the_starter_while_they_are_in() {
        let stays = [
            stay("a", "ann", "2026-12-25T10:00:00Z"),
            stay("b", "bob", "2026-12-25T09:00:00Z"),
        ];
        assert_eq!(starter(&stays, "ann"), Some("ann"));
    }

    #[test]
    fn when_the_creator_has_left_the_one_who_joined_first_is_the_starter() {
        let stays = [
            stay("c", "cy", "2026-12-25T12:00:00Z"),
            stay("b", "bob", "2026-12-25T09:00:00Z"),
        ];
        assert_eq!(starter(&stays, "ann"), Some("bob"));
    }

    #[test]
    fn a_stay_closed_by_a_race_ends_and_shows_no_history() {
        let closed = race_close("2026-12-25T10:00:00Z");
        assert_eq!(
            closed.get("leftAt").unwrap(),
            &vec!["2026-12-25T10:00:00Z".to_owned()]
        );
        assert_eq!(
            closed.get("sharedHistory").unwrap(),
            &vec!["false".to_owned()]
        );
    }

    #[test]
    fn an_empty_conversation_has_no_starter() {
        assert_eq!(starter(&[], "ann"), None);
    }
}
