//! The rules of [`GuardAttach`]: the three refusals that keep a guard from being attached wrongly.
//!
//! Pattern: Test Kit with a harness: the implementor says how to get a fresh module, which store it sits on and how
//! to register a provider on it; the kit then tries each wrong attach and names the rule that broke.

use std::sync::Arc;

use async_trait::async_trait;

use super::fake::{FakeGuard, FakeLookup};
use crate::refusal::{GUARD_ATTACHED, PROVIDERS_REGISTERED, STORE_SHARED};
use crate::{GuardAttach, StoreIdentity};

/// What the kit needs to know about the module under test.
#[async_trait]
pub trait AttachHarness: Send + Sync {
    /// The module under test.
    type Module: GuardAttach + Send + Sync;

    /// A new module with nothing attached and no provider.
    async fn fresh(&self) -> Self::Module;

    /// The store the module sits on.
    fn own_store(&self, module: &Self::Module) -> StoreIdentity;

    /// Register a provider on the module, the way a program does.
    async fn register_provider(&self, module: &Self::Module);
}

fn attach<M: GuardAttach>(module: &M, store: Option<StoreIdentity>) -> Result<M::Port, String> {
    module
        .attach(Arc::new(FakeGuard), Arc::new(FakeLookup), store)
        .map_err(|refusal| refusal.detail().to_owned())
}

fn must_refuse<M: GuardAttach>(module: &M, store: Option<StoreIdentity>, code: &str, rule: &str) {
    match attach(module, store) {
        Ok(_) => panic!("{rule}: the attach must be refused"),
        Err(detail) => assert_eq!(detail, code, "{rule}: wrong refusal"),
    }
}

/// Rules: (a) a second attach is refused (`guard-attached`); (b) an attach after a provider is registered is
/// refused (`providers-registered`); (c) a guard that shares the module's store is refused (`store-shared`).
pub async fn check_attach<H: AttachHarness>(harness: &H) {
    let other = StoreIdentity::new(usize::MAX);

    let module = harness.fresh().await;
    assert!(
        attach(&module, Some(other)).is_ok(),
        "a first attach on another store must work"
    );
    must_refuse(&module, Some(other), GUARD_ATTACHED, "a second attach");

    let module = harness.fresh().await;
    harness.register_provider(&module).await;
    must_refuse(
        &module,
        Some(other),
        PROVIDERS_REGISTERED,
        "an attach after a provider",
    );

    let module = harness.fresh().await;
    let own = harness.own_store(&module);
    must_refuse(
        &module,
        Some(own),
        STORE_SHARED,
        "a guard on the module's own store",
    );
}
