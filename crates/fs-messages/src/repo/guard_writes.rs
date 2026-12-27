//! `GuardPort` as an implementor of the contract's write port.
//!
//! Pattern: Adapter: `GuardWrites` of `fs-module-messages-contract` over the port's own methods. A failure of the
//! module is told to the guard as a refusal: `not-found` for what is not there, `unavailable` for the rest, by a code
//! and never with the module's own error text.

use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_module_messages_contract::refusal::{not_found, unavailable};
use fs_module_messages_contract::{
    GuardProfile, GuardWrites, PlacedCall, SettledCalls, ToolCall, TurnStop,
};
use fs_objects::ObjectId;

use super::guard_port::GuardPort;
use crate::error::Error;

/// The code of every refusal that is not `not-found`, here and in the other adapters of the contract (never the module's own error text).
pub(super) const UNAVAILABLE_CODE: &str = "message-module-unavailable";

fn refusal_of(error: &Error) -> Refusal {
    match error {
        Error::NotFound(id) => not_found(&id.to_string()),
        _ => unavailable(UNAVAILABLE_CODE),
    }
}

#[async_trait]
impl GuardWrites for GuardPort {
    async fn place_question(
        &self,
        conversation: Option<ObjectId>,
        profile: &GuardProfile,
        call: ToolCall,
    ) -> Result<PlacedCall, Refusal> {
        Self::place_question(self, conversation, profile.as_str(), call)
            .await
            .map_err(|e| refusal_of(&e))
    }

    async fn update_call(&self, message: ObjectId, call: ToolCall) -> Result<(), Refusal> {
        Self::update_call(self, message, call)
            .await
            .map_err(|e| refusal_of(&e))
    }

    async fn announce_call(
        &self,
        conversation: ObjectId,
        message: ObjectId,
        call: ToolCall,
    ) -> Result<(), Refusal> {
        Self::announce_call(self, conversation, message, call)
            .await
            .map_err(|e| refusal_of(&e))
    }

    async fn delete_settled_question(&self, message: ObjectId) -> Result<(), Refusal> {
        Self::delete_settled_question(self, message)
            .await
            .map_err(|e| refusal_of(&e))
    }

    async fn settle_open_calls(
        &self,
        conversation: Option<ObjectId>,
    ) -> Result<SettledCalls, Refusal> {
        Self::settle_open_calls(self, conversation)
            .await
            .map_err(|e| refusal_of(&e))
    }

    async fn stop_turns(
        &self,
        conversation: Option<ObjectId>,
        wait: Duration,
    ) -> Result<Vec<TurnStop>, Refusal> {
        Self::stop_turns(self, conversation, wait)
            .await
            .map_err(|e| refusal_of(&e))
    }
}
