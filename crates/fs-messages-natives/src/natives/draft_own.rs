//! `draft.edit` and `draft.delete`: the person a draft is for changes it or throws it away. An AI seat never does either: it drafts, the
//! person decides.
//!
//! Pattern: Command over the host's unit. Both words read the draft through the host, which shows it to the person it is `for` only, so
//! any other draft is as good as not there. `draft.edit` names the revision the person saw (`seen`): a draft that changed since is refused
//! with `changed`. The AI mark (`aiWritten`) is never touched: a text an AI wrote stays marked after the person edited it.

use fs_kernel_interfaces::module::{Applied, Initiator};
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_kernel_types::BasicValue as _;
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Stored, Write, WriteKind};

use super::message_send::MAX_BODY;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_person, refuse, unknown};

const EDIT: &str = "draft.edit";
const DELETE: &str = "draft.delete";

/// `draft.edit {id, body, seen}`.
pub struct DraftEdit {
    kinds: Kinds,
}

/// `draft.delete {id}`.
pub struct DraftDelete {
    kinds: Kinds,
}

impl DraftEdit {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl DraftDelete {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for DraftEdit {
    fn key(&self) -> &str {
        EDIT
    }
}

impl Keyed for DraftDelete {
    fn key(&self) -> &str {
        DELETE
    }
}

/// The draft `id` of the person who asks (the host shows it to the person it is for only); anything else is "not there".
async fn own_draft(
    unit: &HostUnit,
    kinds: &Kinds,
    sent: &Stamped,
    id: &str,
) -> Result<Stored, fs_kernel_interfaces::module::Refusal> {
    let who = sent.who();
    if who.initiator() != Initiator::Person {
        return Err(not_a_person());
    }
    let me = who.person().id.canonical();
    let draft = unit
        .scoped(&kinds.draft)
        .get(id)
        .await?
        .filter(|d| !d.trashed)
        .ok_or_else(|| unknown("draft", id))?;
    if draft.fields.get("for").and_then(|v| v.first()) != Some(&me) {
        return Err(unknown("draft", id));
    }
    Ok(draft)
}

impl Handler<HostUnit> for DraftEdit {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "body", "seen"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the draft, is needed"))?;
            let body = given.one("body").ok_or_else(|| bad("`body` is needed"))?;
            let seen = given.one("seen").ok_or_else(|| {
                bad("`seen`, the revision of the draft the person saw, is needed")
            })?;
            if body.trim().is_empty() {
                return Err(bad("`body` is empty"));
            }
            if body.chars().count() > MAX_BODY {
                return Err(bad(format!("`body` is longer than {MAX_BODY} characters")));
            }
            let draft = own_draft(unit, &self.kinds, sent, id).await?;
            if draft.revision != seen {
                return Err(refuse(
                    "changed",
                    409,
                    "the draft changed after the person saw it: look again before editing",
                ));
            }
            let mut edit = Fields::new();
            edit.insert("body".into(), vec![body.to_owned()]);
            unit.scoped(&self.kinds.draft)
                .write(vec![Write::on(
                    &draft.id,
                    &draft.revision,
                    WriteKind::Update(edit),
                )])
                .await?;
            let mut done = Applied::default();
            id.clone_into(&mut done.record);
            "draft-edited".clone_into(&mut done.text);
            Ok(done)
        })
    }
}

impl Handler<HostUnit> for DraftDelete {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the draft, is needed"))?;
            let draft = own_draft(unit, &self.kinds, sent, id).await?;
            unit.scoped(&self.kinds.draft)
                .write(vec![Write::on(
                    &draft.id,
                    &draft.revision,
                    WriteKind::Trash(true),
                )])
                .await?;
            let mut done = Applied::default();
            id.clone_into(&mut done.record);
            "draft-deleted".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
