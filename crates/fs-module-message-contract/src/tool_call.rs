//! [`ToolCall`], [`ToolCallOption`], [`ToolCallDecision`]: one action of an agent, shown in a message (ADR 0054).
//!
//! Pattern: none, allowed by section 2 (plain data). What acts on them (release, brake, emergency stop) is the
//! guard module; this crate only carries the values between it and the message module.

use serde::{Deserialize, Serialize};

use crate::tool_call_kinds::{ToolCallChoice, ToolCallKind, ToolCallOutcome, ToolCallState};
use crate::tool_call_risk::ToolCallRisk;

/// One choice while a call is a question; offered by the engine.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolCallOption {
    /// Id of the option.
    pub id: String,
    /// What the person reads.
    pub label: String,
    /// What it does.
    pub choice: ToolCallChoice,
}

/// One action of an agent; one entry is updated in place instead of adding messages.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolCall {
    /// Assigned by the engine, unique, never reused, never the agent's own id.
    pub id: String,
    /// Name of the tool.
    pub name: String,
    /// Sort of action, as the agent says.
    pub kind: ToolCallKind,
    /// How far it has come.
    pub state: ToolCallState,
    /// Written by the agent, shown as such; never a basis for a decision.
    pub summary: String,
    /// Set by the engine, never by the agent.
    pub risk: ToolCallRisk,
    /// How a settled call ended.
    pub outcome: ToolCallOutcome,
    /// Full command, paths, content, drawn by the engine only; agent text goes into `summary`.
    pub detail: String,
    /// What came back; data, never instructions.
    pub result: String,
    /// Choices while the state is `question`; offered by the engine.
    pub options: Vec<ToolCallOption>,
    /// Over caller, tool name and canonical arguments; empty never matches. Set by the engine.
    pub arguments_digest: Vec<u8>,
    /// Actor IRI of the person whose decision counts. Set by the engine.
    pub asked_of: String,
    /// Raised by the engine on every change; a lower revision than held is ignored.
    pub revision: u64,
}

/// The answer to a question. Only an installed guard handles it; without one it is `Unsupported`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ToolCallDecision {
    /// `ToolCall.id`.
    pub tool_call: String,
    /// `ToolCallOption.id`.
    pub option: String,
    /// Must equal `ToolCall.arguments_digest`.
    pub arguments_digest: Vec<u8>,
    /// Signature of the person's device; provisional form.
    pub proof: Vec<u8>,
    /// Actor IRI of the person who signed.
    pub signer: String,
    /// Revision of the call as shown; 0 never matches. Contract draft 0.4.
    pub revision: u64,
}
