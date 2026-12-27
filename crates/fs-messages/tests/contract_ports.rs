//! `MessengerRepo` keeps the rules of the contract's read port and attach trait: it runs the shared kits and proves
//! the three attach refusals on the real repo.
//!
//! Pattern: Test Kit run on the real implementor.

mod common;

use std::sync::Arc;

use async_trait::async_trait;
use common::{account, raw, setup};
use fs_messages::{Ingest, Ingested, Messenger, MessengerRepo, Provider};
use fs_module_messages_contract::conformance::{
    AttachHarness, FakeGuard, FakeLookup, check_attach, check_reads, check_writes,
};
use fs_module_messages_contract::refusal::{GUARD_ATTACHED, PROVIDERS_REGISTERED, STORE_SHARED};
use fs_module_messages_contract::{GuardAttach, MessageReads, StoreIdentity};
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

/// The real repo, for the attach kit.
struct RepoHarness;

/// A provider that offers nothing: it only has to be registered.
struct Idle;

#[async_trait]
impl Provider for Idle {
    fn capabilities(&self) -> fs_kernel_interfaces::Capabilities {
        fs_kernel_interfaces::Capabilities::new("idle")
    }
}

#[async_trait]
impl AttachHarness for RepoHarness {
    type Module = MessengerRepo;

    async fn fresh(&self) -> MessengerRepo {
        setup().await.0
    }

    fn own_store(&self, module: &MessengerRepo) -> StoreIdentity {
        StoreIdentity::new(module.store_address())
    }

    async fn register_provider(&self, module: &MessengerRepo) {
        module.register_provider(ObjectId::new(), Arc::new(Idle));
    }
}

#[tokio::test]
async fn the_repo_passes_the_attach_kit() {
    check_attach(&RepoHarness).await;
}

/// The code of the refusal of an attach; the attach must be refused.
fn refused(repo: &MessengerRepo, store: Option<StoreIdentity>) -> String {
    match repo.attach(Arc::new(FakeGuard), Arc::new(FakeLookup), store) {
        Ok(_) => panic!("must be refused"),
        Err(refusal) => refusal.detail().to_owned(),
    }
}

#[tokio::test]
async fn each_refusal_carries_its_own_code() {
    let (repo, _) = setup().await;
    let own = StoreIdentity::new(repo.store_address());
    assert_eq!(refused(&repo, Some(own)), STORE_SHARED);
    repo.attach(Arc::new(FakeGuard), Arc::new(FakeLookup), None)
        .unwrap();
    assert_eq!(refused(&repo, None), GUARD_ATTACHED);

    let (second, _) = setup().await;
    second.register_provider(ObjectId::new(), Arc::new(Idle));
    assert_eq!(refused(&second, None), PROVIDERS_REGISTERED);
}

#[tokio::test]
async fn the_port_the_repo_hands_back_passes_the_write_kit() {
    let (repo, _) = setup().await;
    let port = repo
        .attach(Arc::new(FakeGuard), Arc::new(FakeLookup), None)
        .expect("attach");
    check_writes(&port).await;
}
