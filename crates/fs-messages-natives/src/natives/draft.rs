//! `draft.create` and `draft.send`: an AI seat may draft a message, a person alone sends it.
//!
//! Pattern: Command over the host's unit (Template method: the checks come first, then one write). A draft is no message: only the
//! person it is `for` sees it and it never reaches a recipient. `draft.create` fills `for` from the connection's person (the one who
//! started the seat, never an argument) and only for a conversation that person is in. `draft.send` is the person's own act: it names the
//! revision of the draft the person saw (`seen`), a draft that changed since is refused, and the message is made through the SAME send
//! as `message.send` (every check of it applies), written with the person as author and the read-only AI mark when an AI wrote the text.

use fs_kernel_interfaces::module::{Applied, Initiator};
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_kernel_types::BasicValue as _;
use fs_object_host::HostUnit;
use fs_record_words::{Fields, RecordUnit as _, Write, WriteKind};

use super::member::is_member;
use super::message_send::{MAX_BODY, MessageSend, Text};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, not_a_participant, not_a_person, refuse, unknown};

const CREATE: &str = "draft.create";
const SEND: &str = "draft.send";

/// `draft.create {conversation, body}`.
pub struct DraftCreate {
    kinds: Kinds,
}

/// `draft.send {id, seen}`.
pub struct DraftSend {
    kinds: Kinds,
    send: MessageSend,
}

impl DraftCreate {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl DraftSend {
    /// The word over the kinds of the sheet, sending through `send`: the same word object that serves `message.send`, so the checks, the
    /// guard of the pairs and the budget are the ones of a message.
    #[must_use]
    pub fn over(kinds: Kinds, send: MessageSend) -> Self {
        Self { kinds, send }
    }
}

impl Keyed for DraftCreate {
    fn key(&self) -> &str {
        CREATE
    }
}

impl Keyed for DraftSend {
    fn key(&self) -> &str {
        SEND
    }
}

impl Handler<HostUnit> for DraftCreate {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["conversation", "body"], &[])?;
            let conversation = given
                .one("conversation")
                .ok_or_else(|| bad("`conversation` is needed"))?;
            let body = given.one("body").ok_or_else(|| bad("`body` is needed"))?;
            if body.trim().is_empty() {
                return Err(bad("`body` is empty"));
            }
            if body.chars().count() > MAX_BODY {
                return Err(bad(format!("`body` is longer than {MAX_BODY} characters")));
            }
            let who = sent.who();
            let by_ai = match who.initiator() {
                Initiator::Person => false,
                Initiator::Ai => true,
                _ => return Err(not_a_person()),
            };
            // the person the draft is for: the one of the connection (the voucher of an AI seat), never an argument
            let person = who.person().id.canonical();
            if !is_member(unit, &self.kinds.membership, conversation, &person).await? {
                return Err(not_a_participant(conversation));
            }
            let mut fields = Fields::new();
            fields.insert("conversation".into(), vec![conversation.to_owned()]);
            fields.insert("for".into(), vec![person]);
            fields.insert("body".into(), vec![body.to_owned()]);
            fields.insert("aiWritten".into(), vec![by_ai.to_string()]);
            let made = unit
                .scoped(&self.kinds.draft)
                .write(vec![Write::create(fields)])
                .await?;
            let mut done = Applied::default();
            done.record = made.object;
            "draft-made".clone_into(&mut done.text);
            Ok(done)
        })
    }
}

impl Handler<HostUnit> for DraftSend {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "seen"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the draft, is needed"))?;
            let seen = given.one("seen").ok_or_else(|| {
                bad("`seen`, the revision of the draft the person saw, is needed")
            })?;
            // the person's own act: an AI or a bot seat never sends, whatever its ceiling says
            let who = sent.who();
            if who.initiator() != Initiator::Person {
                return Err(not_a_person());
            }
            let me = who.person().id.canonical();
            // the host shows a draft to the person it is for only: any other draft is as good as not there
            let draft = unit
                .scoped(&self.kinds.draft)
                .get(id)
                .await?
                .filter(|d| !d.trashed)
                .ok_or_else(|| unknown("draft", id))?;
            let field = |name: &str| draft.fields.get(name).and_then(|v| v.first()).cloned();
            if field("for").as_deref() != Some(me.as_str()) {
                return Err(unknown("draft", id));
            }
            if draft.revision != seen {
                return Err(refuse(
                    "changed",
                    409,
                    "the draft changed after the person saw it: look again before sending",
                ));
            }
            let conversation = field("conversation").ok_or_else(|| unknown("draft", id))?;
            let body = field("body").ok_or_else(|| unknown("draft", id))?;
            let text = Text {
                body: &body,
                reply_to: None,
                ai_marked: field("aiWritten").as_deref() == Some("true"),
            };
            // the draft leaves first (the revision it was read at is the lock: a second send of it is refused), the message follows; a
            // refusal of the send puts the draft back
            unit.scoped(&self.kinds.draft)
                .write(vec![Write::on(
                    &draft.id,
                    &draft.revision,
                    WriteKind::Trash(true),
                )])
                .await?;
            match self
                .send
                .deliver(unit, sent, &me, &conversation, &text)
                .await
            {
                Ok(message) => {
                    let mut done = Applied::default();
                    done.record = message;
                    "message-sent".clone_into(&mut done.text);
                    Ok(done)
                }
                Err(refusal) => {
                    if let Some(now) = unit.scoped(&self.kinds.draft).get(id).await? {
                        unit.scoped(&self.kinds.draft)
                            .write(vec![Write::on(
                                &now.id,
                                &now.revision,
                                WriteKind::Trash(false),
                            )])
                            .await?;
                    }
                    Err(refusal)
                }
            }
        })
    }
}
