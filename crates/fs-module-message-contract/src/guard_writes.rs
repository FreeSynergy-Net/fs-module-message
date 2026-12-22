//! [`GuardWrites`]: the write side of the message kind, as the guard needs it.
//!
//! Pattern: Port (the partner of [`crate::MessageReads`]): what the engine guard writes into the message module
//! and what it asks of the providers, named once. `GuardAttach::Port` is a `GuardWrites`, so the guard talks to
//! any message module, and a door client can implement it later.

use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_objects::ObjectId;

use crate::tool_call::ToolCall;
use crate::turn_stop::TurnStop;

/// The profile whose own guard conversation a question goes into, never empty.
///
/// Pattern: Value Object (parse, don't validate): built once at the edge.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GuardProfile(String);

impl GuardProfile {
    /// The profile named in `text`, trimmed; `None` if nothing is left.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where a question was put.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedCall {
    /// Its conversation.
    pub conversation: ObjectId,
    /// Its message.
    pub message: ObjectId,
}

/// What settling found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettledCalls {
    /// Calls now settled as `cancelled`.
    pub settled: usize,
    /// Marked records that could not be read, so what they show stays.
    pub unreadable: usize,
}

/// What the guard writes and asks. Implemented by what `GuardAttach::attach` hands back.
#[async_trait]
pub trait GuardWrites: Send + Sync {
    /// Put an engine call, as given, into a new message: into `conversation`, or into the guard conversation of
    /// `profile`.
    async fn place_question(
        &self,
        conversation: Option<ObjectId>,
        profile: &GuardProfile,
        call: ToolCall,
    ) -> Result<PlacedCall, Refusal>;

    /// Replace a call by its id, as given; an empty `detail` keeps the held one. A `settled` call stays final.
    async fn update_call(&self, message: ObjectId, call: ToolCall) -> Result<(), Refusal>;

    /// Tell listeners how a call really stands, without writing anything. An empty `detail` takes the one shown.
    async fn announce_call(
        &self,
        conversation: ObjectId,
        message: ObjectId,
        call: ToolCall,
    ) -> Result<(), Refusal>;

    /// Take away the message of a settled question of the engine. A message that holds anything else stays.
    async fn delete_settled_question(&self, message: ObjectId) -> Result<(), Refusal>;

    /// Settle every open call of `conversation` (or of all conversations) as `cancelled`.
    async fn settle_open_calls(
        &self,
        conversation: Option<ObjectId>,
    ) -> Result<SettledCalls, Refusal>;

    /// Ask providers to end their turns: all of them, or the one of `conversation`. Together they have `wait`.
    async fn stop_turns(
        &self,
        conversation: Option<ObjectId>,
        wait: Duration,
    ) -> Result<Vec<TurnStop>, Refusal>;
}
