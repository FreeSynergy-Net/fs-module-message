//! Who is local: the one question the core asks the person module before it skips a wire.
//!
//! Pattern: Strategy - [`LocalDirectory`] answers for ONE address whether it is a person of THIS installation. The module wiring
//! injects the person-module reader; the default [`NoLocals`] knows nobody, so everything keeps going through a provider (today's
//! behaviour). An answer comes from person records, never from the text of the address.

use async_trait::async_trait;

/// What the directory says about one address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locality {
    /// A person of this installation: delivery is a write into this store, nothing leaves the box.
    Local,
    /// Anybody else (a profile that is no account here, a foreign address): needs a provider and the end-to-end gate.
    Elsewhere,
}

/// Is this address a person of this installation?
#[async_trait]
pub trait LocalDirectory: Send + Sync {
    /// The answer for `address`. A directory that cannot tell says [`Locality::Elsewhere`]: fail closed, the wire gate then judges it.
    async fn locality(&self, address: &str) -> Locality;
}

/// The default: nobody is local.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoLocals;

#[async_trait]
impl LocalDirectory for NoLocals {
    async fn locality(&self, _address: &str) -> Locality {
        Locality::Elsewhere
    }
}
