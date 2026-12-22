//! `MessengerRepo` as an implementor of the contract's attach trait.
//!
//! Pattern: Adapter: `GuardAttach` of `fs-module-message-contract` over `install_guard`. The message module
//! attaches the guard it is handed; the guard never takes the repo. The capability comes back as `Port`.

use std::sync::Arc;

use fs_kernel_interfaces::module::Refusal;
use fs_module_message_contract::refusal::{GUARD_ATTACHED, already_held, unavailable};
use fs_module_message_contract::{EngineGuard, GuardAttach, SenderLookup};

use crate::error::Error;
use crate::repo::{GuardPort, MessengerRepo};

impl GuardAttach for MessengerRepo {
    type Port = GuardPort;

    fn attach(
        &self,
        guard: Arc<dyn EngineGuard>,
        senders: Arc<dyn SenderLookup>,
    ) -> Result<GuardPort, Refusal> {
        self.install_guard(guard, senders).map_err(|e| match e {
            Error::Conflict(_) => already_held(GUARD_ATTACHED),
            other => unavailable(&other.to_string()),
        })
    }
}
