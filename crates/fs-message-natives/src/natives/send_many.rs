//! `message.send-many`: one body to many people, each in their own untitled 1:1 conversation (found, or made as `conversation.create` with
//! `with` makes it), then sent as `message.send` sends. The order of work, the one-person-once rule and the uniform answer are
//! `fs_message_rules::send_many`; this file is the one step that differs (`Delivery` over the host's unit).
//!
//! Pattern: Adapter (`HostDelivery` is the port `Delivery` over the host) inside a Command over the unit. The caller is the sender and the
//! seat of every write (N2): no inner step has another seat and nothing is sent by the system. Every check that can refuse a recipient runs
//! BEFORE the first write for that recipient (N1), so a refused recipient makes no conversation.
//! Limits (data, `data/limits.toml`): the recipients, the bytes of the list and of the body, and the send budget of the caller; when the
//! budget cannot carry the whole list nothing is sent and the whole command is refused.
//! LIMIT, named: a new 1:1 is made WITHOUT a block or circle check (a card: that check is a guard on the creation of a pair, so
//! `conversation.create` gets it too; a condition of the first tag of this word). The real cause of a refused recipient is kept in memory
//! in `HostDelivery::causes` and written nowhere (no stderr, no tracing) until the object host has an owner log port (a card).

use fs_kernel_decision::{Decide as _, Ruling, Why as _};
use fs_kernel_interfaces::module::{Applied, Refusal};
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_message_rules::{
    Delivery, Existing, Item, Recipient, Recipients, Refusal as Rule, ReusePair, send_many,
};
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::RecordUnit as _;

use super::conversation_create::{make_conversation, person_reference};
use super::member::caller_person;
use super::message_send::{MAX_BODY, write_message};
use super::stays::open_stays;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse, time_text};
use crate::kinds::MEMBERSHIP;
use crate::limits::{Budget, Limits, rate_exceeded};

const KEY: &str = "message.send-many";

/// `message.send-many {recipients, body}`.
pub struct SendMany {
    kinds: Kinds,
    limits: Limits,
    budget: Budget,
}

impl SendMany {
    /// The word over the kinds of the sheet, with the limits of the module and the send budget it shares with `message.send`.
    #[must_use]
    pub fn over(kinds: Kinds, limits: Limits, budget: Budget) -> Self {
        Self {
            kinds,
            limits,
            budget,
        }
    }
}

impl Keyed for SendMany {
    fn key(&self) -> &str {
        KEY
    }
}

/// The step that differs: bring `body` to one recipient through the unit, as the caller.
struct HostDelivery<'a> {
    unit: &'a HostUnit,
    kinds: &'a Kinds,
    me: &'a str,
    now: &'a str,
    now_millis: i64,
    budget: &'a Budget,
    /// The real cause of every refused recipient, in memory only (the answer of the command stays uniform).
    causes: Vec<(String, Refusal)>,
}

impl HostDelivery<'_> {
    /// The open untitled 1:1 of the caller and `other`, if there is one: read only. A conversation counts only when BOTH open stays
    /// exist (the rule reads the persons who are in now), so a half-written pair is never reused.
    async fn find_pair(&self, other: &str) -> Result<Option<String>, Refusal> {
        let kind = KindName::parse(MEMBERSHIP)
            .map_err(|_| refuse("internal", 500, "Membership is no kind name"))?;
        let mine = self
            .unit
            .referencing(&kind, "person", self.me, Trashed::Without)
            .await?;
        let rule = ReusePair::of(self.me.to_owned(), other.to_owned());
        for stay in mine.iter().filter(|s| {
            s.stored
                .fields
                .get("leftAt")
                .is_none_or(|v| v.iter().all(String::is_empty))
        }) {
            let Some(conversation) = stay
                .stored
                .fields
                .get("conversation")
                .and_then(|v| v.first())
            else {
                continue;
            };
            let Some(record) = self
                .unit
                .scoped(&self.kinds.conversations)
                .get(conversation)
                .await?
                .filter(|c| !c.trashed)
            else {
                continue;
            };
            let title = record
                .fields
                .get("title")
                .and_then(|v| v.first())
                .filter(|t| !t.is_empty())
                .cloned();
            let now_in = open_stays(self.unit, conversation)
                .await?
                .into_iter()
                .map(|s| s.person)
                .collect();
            if matches!(rule.decide(&Existing { title, now_in }), Ruling::Yes(_)) {
                return Ok(Some(conversation.clone()));
            }
        }
        Ok(None)
    }

    /// One delivery with its real cause; the caller of this turns any refusal into the one reason of the answer.
    async fn deliver_to(&self, to: &Recipient, body: &str) -> Result<(), Refusal> {
        // every check that can refuse comes before the first write (N1)
        let other = to.reference();
        if !person_reference(other) {
            return Err(bad(format!("{other:?} is no person reference")));
        }
        if other == self.me {
            return Err(bad(
                "a message to oneself is no 1:1 (a conversation with oneself is made by conversation.create)",
            ));
        }
        if self.budget.room(self.me, self.now_millis) == 0 {
            return Err(rate_exceeded());
        }
        let conversation = match self.find_pair(other).await? {
            Some(found) => found,
            None => {
                make_conversation(
                    self.unit,
                    self.kinds,
                    self.me,
                    vec![self.me.to_owned(), other.to_owned()],
                    None,
                    self.now,
                )
                .await?
            }
        };
        write_message(
            self.unit,
            self.kinds,
            &conversation,
            self.me,
            body,
            None,
            self.now,
        )
        .await?;
        self.budget.count(self.me, self.now_millis);
        Ok(())
    }
}

impl Delivery for HostDelivery<'_> {
    async fn deliver(&mut self, to: &Recipient, body: &str) -> Result<(), Rule> {
        match self.deliver_to(to, body).await {
            Ok(()) => Ok(()),
            Err(cause) => {
                self.causes.push((to.as_link(), cause));
                Err(Rule::NOT_REACHABLE)
            }
        }
    }
}

/// The refusal of a rule of the module as the answer a caller reads.
fn from_rule(rule: &Rule) -> Refusal {
    let status = if *rule == Rule::TOO_MANY_RECIPIENTS {
        413
    } else {
        400
    };
    refuse("bad-arguments", status, rule.code().to_string())
}

impl Handler<HostUnit> for SendMany {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["recipients", "body"], &[])?;
            let list = given
                .one("recipients")
                .ok_or_else(|| bad("`recipients` is needed"))?;
            let body = given.one("body").ok_or_else(|| bad("`body` is needed"))?;
            if list.len() > self.limits.max_list_bytes {
                return Err(bad(format!(
                    "`recipients` is longer than {} bytes",
                    self.limits.max_list_bytes
                )));
            }
            if body.len() > self.limits.max_body_bytes || body.chars().count() > MAX_BODY {
                return Err(bad(format!(
                    "`body` is longer than {} bytes",
                    self.limits.max_body_bytes
                )));
            }
            let me = caller_person(sent)?;
            let recipients =
                Recipients::parse(list, self.limits.max_recipients).map_err(|r| from_rule(&r))?;
            let links = recipients
                .items()
                .iter()
                .filter(|i| matches!(i, Item::Link(_)))
                .count();
            let now_millis = sent.at().millis();
            // the whole list or nothing: a budget that cannot carry every delivery refuses the command before the first write
            if self.budget.room(&me, now_millis) < links {
                return Err(rate_exceeded());
            }
            let now = time_text(sent.at())?;
            let mut delivery = HostDelivery {
                unit,
                kinds: &self.kinds,
                me: &me,
                now: &now,
                now_millis,
                budget: &self.budget,
                causes: Vec::new(),
            };
            let rows = send_many(&mut delivery, &recipients, body)
                .await
                .map_err(|r| from_rule(&r))?;
            // the answer: a code, and one line `<recipient>TAB<reason>` for every refused recipient (nothing about why beyond the one reason)
            let mut done = Applied::default();
            if rows.is_empty() {
                "message-sent-many".clone_into(&mut done.text);
            } else {
                let refused: Vec<String> = rows
                    .iter()
                    .map(|row| format!("{}\t{}", row.recipient, row.reason.code()))
                    .collect();
                done.text = format!("message-sent-many-refused\n{}", refused.join("\n"));
            }
            Ok(done)
        })
    }
}
