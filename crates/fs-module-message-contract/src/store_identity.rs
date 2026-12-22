//! [`StoreIdentity`]: which store a module sits on, for comparing.
//!
//! Pattern: Value Object: the identity of a store as the module can tell it; two modules on one store would push
//! each other's log, so `GuardAttach::attach` refuses a guard whose identity equals the module's own.

/// Which store, as an opaque number only equal for the same store in this process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StoreIdentity(usize);

impl StoreIdentity {
    /// The identity with this number.
    #[must_use]
    pub fn new(address: usize) -> Self {
        Self(address)
    }
}
