//! `message.send-many`: one body to many people, each in their own untitled 1:1 conversation (found, or made as `conversation.create`
//! with `with` makes it), one row for every recipient that was refused, never stopping on one failure.
//!
//! Pattern: Template Method over a port (`Delivery` is the one step that differs: the native finds or makes the conversation and sends
//! with the SAME checks as `message.send`; this file holds only the order of work, the one-person-once rule and the answer). The caller of the
//! command is the sender; there is no system sender. RIGHTS: the command asks no right of its own beyond `message.send`. What the native checks
//! for a recipient is only what `message.send` checks (the caller is a person, the write is allowed by the host) plus the shape of the link: it
//! makes a NEW 1:1 with persons the caller may never have had contact with, so the native asks the guard of the pairs for every person of the
//! list first (the block check is in; only the circle check is missing, it comes through the same port). At most `max` lines
//! (the limit is data of the module, never a constant of this crate); a refused recipient gets one uniform reason (except the caller's own block), so the answer does not leak
//! whether a person exists. Deviation: none.

use std::collections::HashSet;

use fs_kernel_types::{BasicValue, PERSON_ART_WORDS, Reference};

use crate::refusal::Refusal;

/// The most characters of a bad line that the answer repeats.
const MAX_ECHO: usize = 200;

/// One recipient: a PERSON link `person:<reference>` (`person:urn:uuid:...`, as `event.get` writes it) or a bare reference (`urn:uuid:...`), which
/// means a person. The other art words (`profile`, `group`, `organization`) are not recipients.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Recipient {
    art: &'static str,
    reference: String,
}

impl Recipient {
    /// The canonical link `<art>:<reference>` (the reference in its canonical case, so one person has one text).
    #[must_use]
    pub fn as_link(&self) -> String {
        format!("{}:{}", self.art, self.reference)
    }

    /// The art word (`person`, `profile`, `group`, `organization`).
    #[must_use]
    pub fn art(&self) -> &'static str {
        self.art
    }

    /// The reference in its canonical text.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// Reads one line the way `event.get` writes a participant: `<art>:<reference>` followed by roles that are ignored here, or a bare
    /// reference. Anything else is not a link.
    fn parse(line: &str) -> Option<Self> {
        let token = line.split_whitespace().next()?;
        let (art, rest) = token
            .split_once(':')
            .and_then(|(word, rest)| {
                PERSON_ART_WORDS
                    .iter()
                    .find(|w| w.eq_ignore_ascii_case(word))
                    .map(|w| (*w, rest))
            })
            .unwrap_or(("person", token));
        // A 1:1 is between persons: a group, an organization or a profile line is no recipient (a group line could fan out past the bound).
        if art != "person" {
            return None;
        }
        let reference = Reference::parse(rest).ok()?;
        Some(Self {
            art,
            reference: reference.canonical(),
        })
    }
}

/// One line of the list: a recipient, or the text of a line that is no link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// A link.
    Link(Recipient),
    /// A line that is not a link (it becomes a refused row).
    Bad(String),
}

/// The list of the command, one recipient per line (a line from `event.get` with its roles works), each person once (the first place counts).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipients(Vec<Item>);

impl Recipients {
    /// Reads the list: empty lines are skipped, a repeated link is dropped, a line that is no link stays as a bad item.
    ///
    /// # Errors
    /// `message.no-recipients` when there is no line at all; `message.too-many-recipients` above `max` lines (blank lines do not count: `max`
    /// is a bound on one person's reach per call, and nothing is sent above it).
    pub fn parse(list: &str, max: usize) -> Result<Self, Refusal> {
        let lines = list
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .count();
        if lines > max {
            return Err(Refusal::TOO_MANY_RECIPIENTS);
        }
        let mut seen = HashSet::new();
        let items: Vec<Item> = list
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .filter_map(|line| match Recipient::parse(line) {
                Some(r) if seen.insert(r.clone()) => Some(Item::Link(r)),
                Some(_) => None,
                None => Some(Item::Bad(line.chars().take(MAX_ECHO).collect())),
            })
            .collect();
        if items.is_empty() {
            Err(Refusal::NO_RECIPIENTS)
        } else {
            Ok(Self(items))
        }
    }

    /// The items in the order of the list.
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.0
    }
}

/// The one step that differs: bring `body` to one recipient. The native finds or makes the untitled 1:1 with them and sends with the same
/// checks as `message.send` (rights, the AI bar, the circle rules); any refusal comes back as the reason.
pub trait Delivery {
    /// Sends the body to one recipient.
    fn deliver(
        &mut self,
        to: &Recipient,
        body: &str,
    ) -> impl std::future::Future<Output = Result<(), Refusal>>;
}

/// One refused recipient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The line as written (the link, or the text that was no link).
    pub recipient: String,
    /// Why not.
    pub reason: Refusal,
}

/// Sends `body` to every recipient and answers one row for each that was refused, in the order of the list; an empty answer means all went out.
/// A refusal of one recipient never stops the others, and every refusal is the one reason `message.recipient-not-reachable`.
///
/// # Errors
/// `message.no-body` when the body is empty or only white space (nothing is sent).
pub async fn send_many<D: Delivery>(
    delivery: &mut D,
    recipients: &Recipients,
    body: &str,
) -> Result<Vec<Row>, Refusal> {
    if body.trim().is_empty() {
        return Err(Refusal::NO_BODY);
    }
    let mut refused = Vec::new();
    for item in recipients.items() {
        match item {
            Item::Bad(line) => refused.push(Row {
                recipient: line.clone(),
                reason: Refusal::BAD_LINK,
            }),
            Item::Link(r) => {
                // One reason for every refusal of a recipient (unknown person, blocked by them, not in the circle, no way to reach): the answer
                // must not tell the caller whether a person exists or why they are out of reach. The one exception is the caller's OWN block
                // (`YOU_BLOCKED`): it is the caller's own data and leaks nothing. Any other reason the delivery names becomes the uniform one.
                if let Err(why) = delivery.deliver(r, body).await {
                    refused.push(Row {
                        recipient: r.as_link(),
                        reason: if why == Refusal::YOU_BLOCKED {
                            Refusal::YOU_BLOCKED
                        } else {
                            Refusal::NOT_REACHABLE
                        },
                    });
                }
            }
        }
    }
    Ok(refused)
}
