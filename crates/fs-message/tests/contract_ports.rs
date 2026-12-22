//! `MessengerRepo` keeps the rules of the contract's read port and attach trait: it runs the shared kit.
//!
//! Pattern: Test Kit run on the real implementor.

mod common;

use std::sync::Arc;

use common::{account, raw, setup};
use fs_message::{Ingest, Ingested, Messenger};
use fs_module_message_contract::conformance::{FakeGuard, FakeLookup, check_reads};
use fs_module_message_contract::{GuardAttach, MessageReads};
use fs_objects::ObjectId;

#[tokio::test]
async fn the_repo_passes_the_read_kit() {
    let (repo, _) = setup().await;
    let me = account(&repo, "me@example.org").await;
    let Ingested::Stored(_) = repo.ingest(me.id, raw("m1", "t", "hi")).await.unwrap() else {
        panic!("the message must be stored");
    };
    let page = repo.conversations(None, false, None).await.unwrap();
    let conversation = page.items[0].id;
    check_reads(&repo, conversation).await;
    let entries = repo.entries(conversation, None).await.unwrap();
    assert_eq!(entries.items.len(), 1);
    assert!(repo.entries(ObjectId::new(), None).await.is_err());
}

#[tokio::test]
async fn a_second_guard_is_refused() {
    let (repo, _) = setup().await;
    repo.attach(Arc::new(FakeGuard), Arc::new(FakeLookup))
        .unwrap();
    assert!(
        repo.attach(Arc::new(FakeGuard), Arc::new(FakeLookup))
            .is_err()
    );
}
