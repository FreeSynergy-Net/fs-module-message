//! [`ToolCallRisk`]: how dangerous a call is, as it stands on the wire.
//!
//! Pattern: Value object, wire edge only. The runtime vocabulary is `fs_kernel_risk::RiskClass`; the one
//! conversion pair lives in `risk_class.rs`. Unset and unknown values read as `unknown`, and `unknown` always asks.

use serde::{Deserialize, Serialize};

/// How dangerous a call is. Set by the engine from the contract, never by the agent. Unset and
/// unknown values read as `unknown`, and `unknown` always asks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCallRisk {
    /// Only reads.
    ReadsOnly,
    /// Changes something.
    Changes,
    /// Destroys something; asks every time.
    Destroys,
    /// Acts in the person's name; asks every time.
    ActsForPerson,
    /// Reads something marked sensitive; asks every time. Last in the contract, so older values keep
    /// their number.
    ReadsSensitive,
    /// Not known.
    #[default]
    #[serde(other)]
    Unknown,
}
