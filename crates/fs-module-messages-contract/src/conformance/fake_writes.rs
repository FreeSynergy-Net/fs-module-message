//! An in-memory write side for the fakes, and the kit rows every implementor of [`GuardWrites`] must pass.
//!
//! Pattern: Fake (Test Double) + Test Kit: [`FakeWrites`] keeps the questions it was handed in a list;
//! [`check_writes`] runs the rows against any implementor.

use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;
use fs_objects::ObjectId;

use crate::refusal::not_found;
use crate::{
    GuardProfile, GuardWrites, PlacedCall, SettledCalls, ToolCall, ToolCallOutcome, ToolCallState,
    TurnStop,
};

/// One question the fake holds.
struct Held {
    conversation: ObjectId,
    message: ObjectId,
    call: ToolCall,
}

/// A write side that keeps everything in memory.
#[derive(Default)]
pub struct FakeWrites {
    held: Mutex<Vec<Held>>,
}

impl FakeWrites {
    fn held(&self) -> std::sync::MutexGuard<'_, Vec<Held>> {
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl GuardWrites for FakeWrites {
    async fn place_question(
        &self,
        conversation: Option<ObjectId>,
        _profile: &GuardProfile,
        call: ToolCall,
    ) -> Result<PlacedCall, Refusal> {
        let placed = PlacedCall {
            conversation: conversation.unwrap_or_default(),
            message: ObjectId::new(),
        };
        self.held().push(Held {
            conversation: placed.conversation,
            message: placed.message,
            call,
        });
        Ok(placed)
    }

    async fn update_call(&self, message: ObjectId, call: ToolCall) -> Result<(), Refusal> {
        let mut held = self.held();
        let Some(one) = held.iter_mut().find(|h| h.message == message) else {
            return Err(not_found(&message.to_string()));
        };
        if one.call.state != ToolCallState::Settled {
            let detail = if call.detail.is_empty() {
                one.call.detail.clone()
            } else {
                call.detail.clone()
            };
            one.call = ToolCall { detail, ..call };
        }
        Ok(())
    }

    async fn announce_call(&self, _: ObjectId, _: ObjectId, _: ToolCall) -> Result<(), Refusal> {
        Ok(())
    }

    async fn delete_settled_question(&self, message: ObjectId) -> Result<(), Refusal> {
        // Only the message of a settled question of the engine goes: it holds nothing but settled calls that were asked of someone.
        self.held().retain(|h| {
            !(h.message == message
                && h.call.state == ToolCallState::Settled
                && !h.call.asked_of.is_empty())
        });
        Ok(())
    }

    async fn settle_open_calls(
        &self,
        conversation: Option<ObjectId>,
    ) -> Result<SettledCalls, Refusal> {
        let mut settled = 0;
        for h in self.held().iter_mut() {
            if conversation.is_none_or(|c| c == h.conversation)
                && h.call.state != ToolCallState::Settled
            {
                h.call.state = ToolCallState::Settled;
                h.call.outcome = ToolCallOutcome::Cancelled;
                settled += 1;
            }
        }
        Ok(SettledCalls {
            settled,
            unreadable: 0,
        })
    }

    async fn stop_turns(&self, _: Option<ObjectId>, _: Duration) -> Result<Vec<TurnStop>, Refusal> {
        Ok(Vec::new())
    }
}

/// The rows every [`GuardWrites`] must pass, on a fresh implementor.
pub async fn check_writes(writes: &dyn GuardWrites) {
    let profile = GuardProfile::parse("guard").expect("a name");
    let question = ToolCall {
        id: "c1".into(),
        state: ToolCallState::Question,
        detail: "ask".into(),
        asked_of: "someone".into(),
        ..ToolCall::default()
    };
    let placed = writes
        .place_question(None, &profile, question.clone())
        .await
        .expect("a question can be placed");
    // an update with an empty detail keeps the held one, and does not fail
    let update = ToolCall {
        detail: String::new(),
        ..question.clone()
    };
    writes
        .update_call(placed.message, update)
        .await
        .expect("a held call can be updated");
    // an update of a message nobody placed is refused
    assert!(
        writes
            .update_call(ObjectId::new(), question.clone())
            .await
            .is_err(),
        "update of an unknown message must be refused"
    );
    // announcing writes nothing and does not fail
    writes
        .announce_call(placed.conversation, placed.message, question.clone())
        .await
        .expect("an announcement never fails for want of listeners");
    // an UNSETTLED question is never taken away
    writes
        .delete_settled_question(placed.message)
        .await
        .expect("delete of an open question is no failure");
    writes
        .update_call(placed.message, question.clone())
        .await
        .expect("an open question is still there after a delete");
    // a second message in the same conversation that is no question of the engine (asked of nobody)
    let plain = ToolCall {
        id: "c2".into(),
        asked_of: String::new(),
        ..question.clone()
    };
    let other = writes
        .place_question(Some(placed.conversation), &profile, plain.clone())
        .await
        .expect("a second call can be placed");
    // settling the conversation settles both open calls, and a second time finds none
    let first = writes
        .settle_open_calls(Some(placed.conversation))
        .await
        .expect("settle");
    assert_eq!(first.settled, 2, "both open calls are settled once");
    let second = writes
        .settle_open_calls(Some(placed.conversation))
        .await
        .expect("settle again");
    assert_eq!(second.settled, 0, "a settled call stays final");
    // a settled call stays final: an update that says `question` does not open it again
    let _ = writes.update_call(placed.message, question.clone()).await;
    let again = writes
        .settle_open_calls(Some(placed.conversation))
        .await
        .expect("settle after an update");
    assert_eq!(again.settled, 0, "an update never reopens a settled call");
    // a settled message that is no question of the engine stays
    writes
        .delete_settled_question(other.message)
        .await
        .expect("delete");
    writes
        .update_call(other.message, plain)
        .await
        .expect("a settled message that is no engine question is kept");
    // a settled question of the engine goes; taking it away twice is no failure
    writes
        .delete_settled_question(placed.message)
        .await
        .expect("delete");
    assert!(
        writes.update_call(placed.message, question).await.is_err(),
        "a settled engine question is gone"
    );
    writes
        .delete_settled_question(placed.message)
        .await
        .expect("delete twice");
}
