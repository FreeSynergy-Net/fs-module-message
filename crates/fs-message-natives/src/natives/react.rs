//! `message.react`: the caller reacts to one message with one emoji. One `Reaction` per (message, actor, emoji); asking again changes nothing.
//!
//! Pattern: Command over the host's unit. The message is read through the host, so a message the caller does not see is as good as not
//! there (the same refusal as an unknown id). The reaction is seen by the participants of the conversation (the sheet's `sees`).

use fs_kernel_interfaces::module::{Applied, Refusal};
use fs_kernel_interfaces::object::{Handler, Keyed, KindName, Reply, Stamped};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{HostUnit, Trashed};
use fs_record_words::{Fields, RecordUnit as _, Write};

use super::member::{caller_person, conversation_of_seen_message};
use crate::Kinds;
use crate::args::{Given, set_level};
use crate::errors::{bad, refuse, unknown};
use crate::kinds::REACTION;

const KEY: &str = "message.react";

/// The longest reaction in characters: a flag or a family emoji is a handful of code points joined, never a sentence.
pub(super) const LONGEST: usize = 32;

/// The emoji of the command: given, at most [`LONGEST`] characters, no control character, no line break.
pub(super) fn emoji_of(given: &Given) -> Result<&str, Refusal> {
    let emoji = given
        .one("emoji")
        .ok_or_else(|| bad("`emoji`, the reaction, is needed"))?;
    if emoji.chars().count() > LONGEST || emoji.chars().any(|c| c.is_control() || is_format_mark(c))
    {
        return Err(bad(format!(
            "`emoji` is at most {LONGEST} characters and has no control or invisible format character"
        )));
    }
    Ok(emoji)
}

/// The invisible format characters (Unicode category Cf) an emoji must not carry: the direction marks (isolates, embeddings, overrides, the left and
/// right marks, the Arabic letter mark), the zero-width spaces, the word joiner and the byte order mark, the soft hyphen and the like. They
/// could turn a thread inside out or hide text. Allowed (they are parts of emoji sequences): the joiner U+200D, the variation selectors
/// (not Cf), and the tag characters U+E0020 to U+E007F (the flags of England, Scotland and Wales).
const fn is_format_mark(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200C}'
            | '\u{200E}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{13438}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0001}'
    )
}

/// `message.react {id, emoji}`.
pub struct MessageReact {
    kinds: Kinds,
}

impl MessageReact {
    /// The word over the kinds of the sheet.
    #[must_use]
    pub fn over(kinds: Kinds) -> Self {
        Self { kinds }
    }
}

impl Keyed for MessageReact {
    fn key(&self) -> &str {
        KEY
    }
}

impl Handler<HostUnit> for MessageReact {
    fn run<'a>(&'a self, unit: &'a HostUnit, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let c = &sent.command().what;
            set_level(c)?;
            let given = Given::of(c, &["id", "emoji"], &[])?;
            let id = given
                .one("id")
                .ok_or_else(|| bad("`id`, the message, is needed"))?;
            let emoji = emoji_of(&given)?;
            let actor = caller_person(sent)?;
            let message = unit
                .scoped(&self.kinds.messages)
                .get(id)
                .await?
                .ok_or_else(|| unknown("message", id))?;
            if message.trashed {
                return Err(unknown("message", id));
            }
            conversation_of_seen_message(unit, &message, id, &actor).await?;
            let conversation = message
                .fields
                .get("context")
                .and_then(|v| v.first())
                .ok_or_else(|| unknown("message", id))?
                .clone();
            let kind = KindName::parse(REACTION)
                .map_err(|_| refuse("internal", 500, "Reaction is no kind name"))?;
            let held = unit
                .referencing(&kind, "message", id, Trashed::Without)
                .await?;
            let mut done = Applied::default();
            done.record = id.to_owned();
            if held.iter().any(|r| {
                let f = &r.stored.fields;
                f.get("actor").is_some_and(|v| v.contains(&actor))
                    && f.get("emoji").is_some_and(|v| v.iter().any(|e| e == emoji))
            }) {
                "already-reacted".clone_into(&mut done.text);
                return Ok(done);
            }
            let mut fields = Fields::new();
            fields.insert("message".into(), vec![id.to_owned()]);
            fields.insert("context".into(), vec![conversation]);
            fields.insert("actor".into(), vec![actor]);
            fields.insert("emoji".into(), vec![emoji.to_owned()]);
            unit.scoped(&self.kinds.reactions)
                .write(vec![Write::create(fields)])
                .await?;
            "reacted".clone_into(&mut done.text);
            Ok(done)
        })
    }
}
