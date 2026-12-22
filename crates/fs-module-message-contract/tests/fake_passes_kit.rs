//! The in-memory fake passes the kit it ships with.
//!
//! Pattern: Test Kit run on its own fake.

use fs_module_message_contract::conformance::{
    FakeGuard, FakeLookup, FakeMessages, check_guard, check_lookup, check_reads,
};
use fs_module_message_contract::{MessageEntry, SenderKind};
use fs_objects::ObjectId;

fn entry() -> MessageEntry {
    MessageEntry {
        message: ObjectId::new(),
        sender_kind: SenderKind::Ai,
        calls: Vec::new(),
    }
}

#[tokio::test]
async fn the_fake_messages_pass() {
    let conversation = ObjectId::new();
    let fake =
        FakeMessages::default().with_conversation(conversation, (0..5).map(|_| entry()).collect());
    check_reads(&fake, conversation).await;
}

#[tokio::test]
async fn the_fake_guard_and_lookup_pass() {
    check_guard(&FakeGuard, "someone").await;
    check_lookup(&FakeLookup, "someone").await;
}
