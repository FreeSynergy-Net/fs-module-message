//! `MessengerRepo` as an implementor of the contract's attach trait.
//!
//! Pattern: Adapter: `GuardAttach` of `fs-module-messages-contract` over `install_guard`. The message module
//! attaches the guard it is handed and decides the three refusals itself: a guard on its own store, a provider
//! registered already, a guard attached already. The capability comes back as `Port`.

use std::sync::Arc;

use fs_kernel_interfaces::module::Refusal;
use fs_module_messages_contract::refusal::{
    GUARD_ATTACHED, PROVIDERS_REGISTERED, STORE_SHARED, already_held, unavailable,
};
use fs_module_messages_contract::{EngineGuard, GuardAttach, SenderLookup, StoreIdentity};

use super::guard_port::GuardPort;
use super::guard_writes::UNAVAILABLE_CODE;
use super::handle::MessengerRepo;
use crate::error::Error;

impl GuardAttach for MessengerRepo {
    type Port = GuardPort;

    fn attach(
        &self,
        guard: Arc<dyn EngineGuard>,
        senders: Arc<dyn SenderLookup>,
        store: Option<StoreIdentity>,
    ) -> Result<GuardPort, Refusal> {
        if store == Some(StoreIdentity::new(self.store_address())) {
            return Err(already_held(STORE_SHARED));
        }
        if !self.inner.all_providers().is_empty() {
            return Err(already_held(PROVIDERS_REGISTERED));
        }
        self.install_guard(guard, senders).map_err(|e| match e {
            Error::Conflict(_) => already_held(GUARD_ATTACHED),
            other => {
                eprintln!("fs-messages: the guard could not attach: {other}");
                unavailable(UNAVAILABLE_CODE)
            }
        })
    }
}
