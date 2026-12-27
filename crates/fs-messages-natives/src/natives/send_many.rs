//! `message.send-many`: one body to many people, each in their own untitled 1:1 conversation (found, or made as `conversation.create` with
//! `with` makes it), then sent as `message.send` sends. The order of work, the one-person-once rule and the uniform answer are
//! `fs_messages_rules::send_many`; this file is the one step that differs (`Delivery` over the host's unit).
//!
//! Pattern: Adapter (`HostDelivery` is the port `Delivery` over the host) inside a Command over the unit. The caller is the sender and the
//! seat of every write (N2): no inner step has another seat and nothing is sent by the system. Every check that can refuse a recipient runs
//! BEFORE the first write for that recipient (N1), so a refused recipient makes no conversation.
//! Limits (data, `data/limits.toml`): the recipients, the bytes of the list and of the body, and the send budget of the caller; when the
//! budget cannot carry the whole list nothing is sent and the whole command is refused.
//! The guard of the pairs answers for the whole list before the first write (one call; no guard attached: the whole command is refused). LIMIT,
//! named: the block check is in, only the circle check is missing (it comes through the same port). The real cause of a refused recipient is kept in memory
//! in `HostDelivery::causes` and written nowhere (no stderr, no tracing) until the object host has an owner log port (a card).

use fs_kernel_decision::Why as _;
use fs_kernel_interfaces::module::{Applied, Refusal};
use fs_kernel_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_messages_rules::{Item, Recipients, Refusal as Rule, send_many};
use fs_object_host::HostUnit;

use super::conversation_create::person_reference;
use super::member::caller_person;
use super::message_send::MAX_BODY;
use super::pair_delivery::HostDelivery;
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse, time_text};
use crate::guard::Guard;
use crate::limits::{Budget, Limits, rate_exceeded};

const KEY: &str = "message.send-many";

/// `message.send-many {recipients, body}`.
pub struct SendMany {
    kinds: Kinds,
    limits: Limits,
    budget: Budget,
    guard: Guard,
}

impl SendMany {
    /// The word over the kinds of the sheet, with the limits of the module, the send budget it shares with `message.send` and the guard
    /// of the pairs (none attached: the whole command is refused, nothing is written).
    #[must_use]
    pub fn over(kinds: Kinds, limits: Limits, budget: Budget, guard: Guard) -> Self {
        Self {
            kinds,
            limits,
            budget,
            guard,
        }
    }
}

impl Keyed for SendMany {
    fn key(&self) -> &str {
        KEY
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
            let me = caller_person(sent)?;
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
            let recipients =
                Recipients::parse(list, self.limits.max_recipients).map_err(|r| from_rule(&r))?;
            let links = recipients
                .items()
                .iter()
                .filter(|i| matches!(i, Item::Link(_)))
                .count();
            let now_millis = sent.at().millis();
            // the whole list or nothing: ONE step takes a delivery for every line out of the budget, so commands in flight at the same time
            // cannot spend it twice; a recipient that is refused later keeps its unit (the budget is a bound, not a bill)
            if !self.budget.take(&me, now_millis, links) {
                return Err(rate_exceeded());
            }
            // ONE call to the guard for every person of the list (fail closed: no guard, no command); a person who is no person reference
            // or is the caller is refused by the delivery itself and is not asked about
            let mut asked: Vec<String> = recipients
                .items()
                .iter()
                .filter_map(|i| match i {
                    Item::Link(r) if person_reference(r.reference()) && r.reference() != me => {
                        Some(r.reference().to_owned())
                    }
                    _ => None,
                })
                .collect();
            asked.sort();
            asked.dedup();
            let answers = self.guard.answers(&me, &asked).await?;
            let now = time_text(sent.at())?;
            let mut delivery = HostDelivery {
                unit,
                kinds: &self.kinds,
                me: &me,
                now: &now,
                causes: Vec::new(),
                pairs: None,
                answers,
                leftovers: Vec::new(),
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
