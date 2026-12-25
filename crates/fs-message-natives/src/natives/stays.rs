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

/// The open stays of the conversation: their record, revision and person.
pub(super) async fn open_stays(
    unit: &HostUnit,
    conversation: &str,
) -> Result<Vec<(String, String, String)>, Refusal> {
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

/// After an add: close every open stay of `person` but the one with the smallest id; answers the id of the one that stays open.
pub(super) async fn settle(
    unit: &HostUnit,
    kinds: &Kinds,
    conversation: &str,
    person: &str,
    now: &str,
) -> Result<String, Refusal> {
    let mut mine: Vec<(String, String, String)> = open_stays(unit, conversation)
        .await?
        .into_iter()
        .filter(|(_, _, p)| p == person)
        .collect();
    mine.sort();
    let keep = mine
        .first()
        .map(|(id, _, _)| id.clone())
        .unwrap_or_default();
    for (id, revision, _) in mine.into_iter().skip(1) {
        let mut closed = Fields::new();
        closed.insert("leftAt".into(), vec![now.to_owned()]);
        let write = Write::on(&id, &revision, WriteKind::Update(closed));
        match unit.scoped(&kinds.memberships).write(vec![write]).await {
            Ok(_) => {}
            // the other racer closed the same stay first: the same end
            Err(why) if why.clash().is_some() => {}
            Err(why) => return Err(why),
        }
    }
    Ok(keep)
}
