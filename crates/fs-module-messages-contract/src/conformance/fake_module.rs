//! A fake message module for the attach kit: one that keeps the rules and one that breaks them.
//!
//! Pattern: Fake (Test Double): [`FakeModule`] refuses like the real module; [`LeakyModule`] lets everything
//! through, to prove the kit fails what it should.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;

use super::attach_kit::AttachHarness;
use super::fake_writes::FakeWrites;
use crate::refusal::{GUARD_ATTACHED, PROVIDERS_REGISTERED, STORE_SHARED, already_held};
use crate::{EngineGuard, GuardAttach, SenderLookup, StoreIdentity};

/// The store the fake modules sit on.
const OWN_STORE: usize = 7;

/// A module that keeps the three rules.
#[derive(Default)]
pub struct FakeModule {
    attached: AtomicBool,
    provider: AtomicBool,
}

impl GuardAttach for FakeModule {
    type Port = FakeWrites;

    fn attach(
        &self,
        _: Arc<dyn EngineGuard>,
        _: Arc<dyn SenderLookup>,
        store: Option<StoreIdentity>,
    ) -> Result<FakeWrites, Refusal> {
        if store == Some(StoreIdentity::new(OWN_STORE)) {
            return Err(already_held(STORE_SHARED));
        }
        if self.provider.load(Ordering::SeqCst) {
            return Err(already_held(PROVIDERS_REGISTERED));
        }
        if self.attached.swap(true, Ordering::SeqCst) {
            return Err(already_held(GUARD_ATTACHED));
        }
        Ok(FakeWrites::default())
    }
}

/// A module that accepts every attach: it breaks all three rules.
#[derive(Default)]
pub struct LeakyModule;

impl GuardAttach for LeakyModule {
    type Port = FakeWrites;

    fn attach(
        &self,
        _: Arc<dyn EngineGuard>,
        _: Arc<dyn SenderLookup>,
        _: Option<StoreIdentity>,
    ) -> Result<FakeWrites, Refusal> {
        Ok(FakeWrites::default())
    }
}

/// The harness of the fakes.
pub struct FakeHarness<M>(pub std::marker::PhantomData<M>);

impl<M> Default for FakeHarness<M> {
    fn default() -> Self {
        Self(std::marker::PhantomData)
    }
}

#[async_trait]
impl AttachHarness for FakeHarness<FakeModule> {
    type Module = FakeModule;

    async fn fresh(&self) -> FakeModule {
        FakeModule::default()
    }

    fn own_store(&self, _: &FakeModule) -> StoreIdentity {
        StoreIdentity::new(OWN_STORE)
    }

    async fn register_provider(&self, module: &FakeModule) {
        module.provider.store(true, Ordering::SeqCst);
    }
}

#[async_trait]
impl AttachHarness for FakeHarness<LeakyModule> {
    type Module = LeakyModule;

    async fn fresh(&self) -> LeakyModule {
        LeakyModule
    }

    fn own_store(&self, _: &LeakyModule) -> StoreIdentity {
        StoreIdentity::new(OWN_STORE)
    }

    async fn register_provider(&self, _: &LeakyModule) {}
}
