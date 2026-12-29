//! The twelve words of the module: their declaration (key, object, activity) and the handlers that serve them.
//!
//! Pattern: Registry (one list of the natives, so the host and the tests declare and serve the same words).

use fs_kernel_interfaces::module::{AiAccess, CommandFacts, Refusal};
use fs_kernel_interfaces::object::{CommandKey, Handler, KindName};
use fs_kernel_types::CheckedName as _;
use fs_object_host::{AiCeilings, HostUnit, HostedKind};

use super::{
    AddParticipant, ConversationCreate, DraftCreate, DraftDelete, DraftEdit, DraftSend, MarkRead,
    MarkUnread, MessageEdit, MessageSend, RemoveParticipant, SendMany,
};
use crate::Kinds;
use crate::errors::refuse;
use crate::guard::Guard;
use crate::limits::{Budget, Limits};

/// One native word: its command key (`<kind key>.<word>`) and the AS2 activity. The object it is for is the kind of the key prefix, read from the sheet.
struct Word {
    key: &'static str,
    activity: &'static str,
}

/// The twelve words as `commands.toml` says them.
const WORDS: [Word; 12] = [
    Word {
        key: "conversation.create",
        activity: "Create",
    },
    Word {
        key: "conversation.add-participant",
        activity: "Add",
    },
    Word {
        key: "conversation.remove-participant",
        activity: "Remove",
    },
    Word {
        key: "message.send",
        activity: "Create",
    },
    Word {
        key: "message.send-many",
        activity: "Create",
    },
    Word {
        key: "message.mark-read",
        activity: "Read",
    },
    Word {
        key: "message.mark-unread",
        activity: "Read",
    },
    Word {
        key: "message.edit",
        activity: "Update",
    },
    Word {
        key: "draft.create",
        activity: "Create",
    },
    Word {
        key: "draft.send",
        activity: "Create",
    },
    Word {
        key: "draft.edit",
        activity: "Update",
    },
    Word {
        key: "draft.delete",
        activity: "Delete",
    },
];

/// The facts of the twelve words the module answers itself, to declare next to the words of its kinds. The object of each word is the kind of the
/// key prefix (the sheet says it once); the AI bar is the one of that kind: a word an AI may not send under the `ai_access` of its kind is
/// declared `Barred`, as the host asks of a native that replaces a generic word (`host.start.native-weaker`).
///
/// `ceilings` are the `ai_access` ceilings of the sheet (`JsonSheet::ai_ceilings`); `None` bars every word.
///
/// # Errors
/// A refusal that names the word whose kind the sheet does not serve or whose key is not a valid command key.
pub fn facts(
    hosted: &[HostedKind],
    ceilings: Option<&AiCeilings>,
) -> Result<Vec<CommandFacts>, Refusal> {
    WORDS
        .iter()
        .map(|word| {
            let (kind, name) = hosted
                .iter()
                .find_map(|h| {
                    let rest = word.key.strip_prefix(h.key.as_str())?.strip_prefix('.')?;
                    Some((h, rest))
                })
                .ok_or_else(|| {
                    refuse(
                        "internal",
                        500,
                        format!("the sheet has no kind for {}", word.key),
                    )
                })?;
            let object = kind.kind.description().name.clone();
            let kind_name = KindName::parse(&object)
                .map_err(|why| refuse("internal", 500, format!("{object}: {why:?}")))?;
            let key = CommandKey::parse(word.key)
                .map_err(|why| refuse("internal", 500, format!("{}: {why:?}", word.key)))?;
            let mut fact = CommandFacts::new(key, kind_name, word.activity);
            if ceilings.is_none_or(|c| !c.opens_word(&object, name)) {
                fact.ai = AiAccess::Barred;
            }
            // sending, editing and deleting a draft are the person's own acts: human-only bars an AI by itself (declaring both is refused as redundant)
            if matches!(word.key, "draft.send" | "draft.edit" | "draft.delete") {
                fact.human_only = true;
                fact.ai = AiAccess::Open;
            }
            Ok(fact)
        })
        .collect()
}

/// The handlers of the natives over `kinds` and the `limits` of the module, to hand to `Natives::of`. The words that send share ONE
/// send budget (counted in memory) and ask the same `guard` of the pairs (none attached: every new pair and every send into a talk of two is refused), so a loop of `message.send` and `message.send-many` spends the same allowance.
#[must_use]
pub fn handlers(kinds: &Kinds, limits: &Limits, guard: &Guard) -> Vec<Box<dyn Handler<HostUnit>>> {
    let budget = Budget::of(limits);
    let send = MessageSend::over(kinds.clone(), budget.clone(), guard.clone());
    vec![
        Box::new(ConversationCreate::over(kinds.clone(), guard.clone())),
        Box::new(MessageSend::over(
            kinds.clone(),
            budget.clone(),
            guard.clone(),
        )),
        Box::new(SendMany::over(
            kinds.clone(),
            *limits,
            budget,
            guard.clone(),
        )),
        Box::new(MarkRead::over(kinds.clone())),
        Box::new(MarkUnread::over(kinds.clone())),
        Box::new(MessageEdit::over(kinds.clone())),
        Box::new(AddParticipant::over(kinds.clone(), guard.clone())),
        Box::new(RemoveParticipant::over(kinds.clone())),
        Box::new(DraftCreate::over(kinds.clone())),
        Box::new(DraftSend::over(kinds.clone(), send)),
        Box::new(DraftEdit::over(kinds.clone())),
        Box::new(DraftDelete::over(kinds.clone())),
    ]
}
