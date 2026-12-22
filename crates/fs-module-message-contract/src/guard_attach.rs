//! [`GuardAttach`]: how a guard gets into a message module.
//!
//! Pattern: Dependency Inversion: the message module attaches the guard it is handed; the guard never takes the
//! module's store. `Port` is what the module hands back for the guard's own writes (the message module's capability
//! object), so this contract names no module type.

use std::sync::Arc;

use fs_kernel_interfaces::module::Refusal;

use crate::engine_guard::{EngineGuard, SenderLookup};
use crate::guard_writes::GuardWrites;
use crate::store_identity::StoreIdentity;

/// Implemented by the message module.
pub trait GuardAttach {
    /// The capability handed back on success: the right to write what the engine itself says about a call.
    type Port: GuardWrites;

    /// Put the guard in: `decide` and `stop` go to it from now on. `store` is the store the guard writes to, if it can
    /// say. Refused (see `refusal`): a second guard (`guard-attached`), a provider registered already
    /// (`providers-registered`), a guard on the module's own store (`store-shared`).
    fn attach(
        &self,
        guard: Arc<dyn EngineGuard>,
        senders: Arc<dyn SenderLookup>,
        store: Option<StoreIdentity>,
    ) -> Result<Self::Port, Refusal>;
}
