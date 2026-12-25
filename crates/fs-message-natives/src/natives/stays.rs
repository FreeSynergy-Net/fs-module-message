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
    let any_narrower = mine.iter().any(|s| !s.shared);
    for stay in mine.iter().skip(1) {
        let mut closed = Fields::new();
        closed.insert("leftAt".into(), vec![now.to_owned()]);
        let write = Write::on(&stay.id, &stay.revision, WriteKind::Update(closed));
        match unit.scoped(&kinds.memberships).write(vec![write]).await {
            Ok(_) => {}
            // the other racer closed the same stay first: the same end
            Err(why) if why.clash().is_some() => {}
            Err(why) => return Err(why),
        }
    }
    if keep_shared && any_narrower {
        let mut narrower = Fields::new();
        narrower.insert("sharedHistory".into(), vec!["false".into()]);
        let write = Write::on(&keep_id, &keep_revision, WriteKind::Update(narrower));
        match unit.scoped(&kinds.memberships).write(vec![write]).await {
            Ok(_) => {}
            Err(why) if why.clash().is_some() => {}
            Err(why) => return Err(why),
        }
    }
    Ok(keep_id)
}

#[cfg(test)]
mod tests {
    use super::{Stay, starter};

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
    fn an_empty_conversation_has_no_starter() {
        assert_eq!(starter(&[], "ann"), None);
    }
}
