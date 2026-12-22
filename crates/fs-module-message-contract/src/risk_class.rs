//! The one conversion pair between the wire value [`ToolCallRisk`] and the runtime `RiskClass`.
//!
//! Pattern: Adapter (two pure functions, nowhere else): fail-safe both ways. What has no exact partner becomes
//! what asks every time (`Unknown`), never what asks less.

use fs_kernel_risk::RiskClass;

use crate::tool_call_risk::ToolCallRisk;

/// The runtime class of a wire value. `ReadsSensitive` has no class of its own (the engine decides sensitivity at
/// the object), so it becomes `Unknown`, which asks every time like it does.
#[must_use]
pub fn risk_class_of(wire: ToolCallRisk) -> RiskClass {
    match wire {
        ToolCallRisk::ReadsOnly => RiskClass::Read,
        ToolCallRisk::Changes => RiskClass::Change,
        ToolCallRisk::Destroys => RiskClass::Destructive,
        ToolCallRisk::ActsForPerson => RiskClass::ActsInName,
        ToolCallRisk::ReadsSensitive | ToolCallRisk::Unknown => RiskClass::Unknown,
    }
}

/// The wire value of a runtime class. `Add` is a kind of change on the wire; `Excluded` never becomes a tool, so it
/// reads as `Unknown`, which asks every time.
#[must_use]
pub fn wire_risk_of(class: RiskClass) -> ToolCallRisk {
    match class {
        RiskClass::Read => ToolCallRisk::ReadsOnly,
        RiskClass::Add | RiskClass::Change => ToolCallRisk::Changes,
        RiskClass::Destructive => ToolCallRisk::Destroys,
        RiskClass::ActsInName => ToolCallRisk::ActsForPerson,
        RiskClass::Excluded | RiskClass::Unknown => ToolCallRisk::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_asks_less_after_a_round_trip() {
        for wire in [
            ToolCallRisk::ReadsOnly,
            ToolCallRisk::Changes,
            ToolCallRisk::Destroys,
            ToolCallRisk::ActsForPerson,
            ToolCallRisk::ReadsSensitive,
            ToolCallRisk::Unknown,
        ] {
            let class = risk_class_of(wire);
            let back = risk_class_of(wire_risk_of(class));
            assert_eq!(back, class, "{wire:?}");
        }
    }

    #[test]
    fn a_class_that_asks_always_stays_one() {
        for class in [
            RiskClass::Destructive,
            RiskClass::ActsInName,
            RiskClass::Unknown,
        ] {
            assert!(risk_class_of(wire_risk_of(class)).asks_always());
        }
    }
}
