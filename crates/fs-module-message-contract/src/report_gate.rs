//! [`ReportGate`]: whether a report of a tool call may land as it is.
//!
//! Pattern: Value Object with a fail-safe default: in doubt shut.

/// The answer of `EngineGuard::open_for_reports`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ReportGate {
    /// The program is open: reports land as they are.
    Open,
    /// Stopped, not open, or cannot say: a report is kept as `cancelled`.
    #[default]
    Shut,
}
