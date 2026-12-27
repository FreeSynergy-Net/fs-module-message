//! The in-memory fake passes the kit it ships with.
//!
//! Pattern: Test Kit run on its own fake.

use fs_module_messages_contract::conformance::{
    FakeGuard, FakeHarness, FakeLookup, FakeMessages, FakeModule, FakeWrites, LeakyModule,
    check_attach, check_guard, check_lookup, check_reads, check_writes,
};
use fs_module_messages_contract::{MessageEntry, SenderKind, SenderName};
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
    let someone = SenderName::parse("someone").unwrap();
    check_guard(&FakeGuard, &someone).await;
    check_lookup(&FakeLookup, &someone).await;
}

#[tokio::test]
async fn the_fake_module_passes_the_attach_kit() {
    check_attach(&FakeHarness::<FakeModule>::default()).await;
}

#[tokio::test]
#[should_panic(expected = "the attach must be refused")]
async fn a_leaky_module_fails_the_attach_kit() {
    check_attach(&FakeHarness::<LeakyModule>::default()).await;
}

#[test]
fn an_empty_sender_is_no_sender() {
    assert!(SenderName::parse("  ").is_none());
}

#[tokio::test]
async fn the_fake_writes_pass_the_write_kit() {
    check_writes(&FakeWrites::default()).await;
}
