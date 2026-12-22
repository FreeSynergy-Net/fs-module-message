//! The small enums of one tool call: [`ToolCallKind`], [`ToolCallState`], [`ToolCallOutcome`], [`ToolCallChoice`].
//!
//! Pattern: Value objects with fail-safe defaults: unset `risk` is `unknown`, unset `choice` is `refuse`, also for
//! old records and for values a newer program wrote. They travel by name, so `#[serde(other)]` names the fallback.

use serde::{Deserialize, Serialize};

/// What sort of action. Written by the agent, so never a basis for a decision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCallKind {
    /// Reads something.
    Reads,
    /// Writes something.
    Writes,
    /// Runs a command.
    RunsCommand,
    /// Uses a connected tool.
    ConnectedTool,
    /// Not known. Unset and unrecognised values read as this.
    #[default]
    #[serde(other)]
    Unknown,
}

/// How far a call has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCallState {
    /// Still being formed.
    Forming,
    /// Running.
    Working,
    /// Waits for an answer of a person.
    Question,
    /// Over; `outcome` says how it ended.
    Settled,
    /// Not known: no guess. Not in the contract, whose ordinal 0 is `forming`; see `DESIGN.md`.
    #[default]
    #[serde(other)]
    Unknown,
}

/// How a settled call ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCallOutcome {
    /// Not over yet.
    #[default]
    Open,
    /// Done.
    Done,
    /// Failed.
    Failed,
    /// Refused.
    Refused,
    /// Cancelled.
    Cancelled,
    /// A value this version does not know: no guess. Not in the contract; see `DESIGN.md`.
    #[serde(other)]
    Unknown,
}

/// What an option does. Unset and unknown values read as `refuse`; there is no "always".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCallChoice {
    /// Allow exactly these arguments, once.
    AllowOnce,
    /// Allow this caller and this risk class.
    AllowClass,
    /// Refuse.
    #[default]
    #[serde(other)]
    Refuse,
}
