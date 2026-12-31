//! [`CredentialKind`], [`Ability`] and [`Capabilities`]: what a provider says about itself.
//!
//! Pattern: Value Objects. The credential is NOT part of the port: a connection gets its secret as a lease for one call and never keeps
//! it; here only the KIND of credential is named, so a page can say what it asks the owner for. Both enums are open for growth
//! (`non_exhaustive`): a new kind (`UserSession`) arrives with its own head and breaks no implementor.

use crate::{AccountLimits, AddressScheme};

/// What kind of credential an account holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CredentialKind {
    /// A token of a bot made for the purpose (Telegram, Matrix access token).
    BotToken,
}

/// What a provider can do for an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ability {
    /// Send text to an address.
    Send,
    /// Fetch what arrived, by a cursor.
    Fetch,
}

/// What one account of a service says about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capabilities {
    scheme: AddressScheme,
    credential: CredentialKind,
    abilities: Vec<Ability>,
    limits: AccountLimits,
}

impl Capabilities {
    /// Builds the statement of a provider.
    #[must_use]
    pub const fn new(
        scheme: AddressScheme,
        credential: CredentialKind,
        abilities: Vec<Ability>,
        limits: AccountLimits,
    ) -> Self {
        Self {
            scheme,
            credential,
            abilities,
            limits,
        }
    }

    /// The service of this account.
    #[must_use]
    pub const fn scheme(&self) -> &AddressScheme {
        &self.scheme
    }

    /// The kind of credential the account holds.
    #[must_use]
    pub const fn credential(&self) -> CredentialKind {
        self.credential
    }

    /// Does the account give this ability?
    #[must_use]
    pub fn can(&self, ability: Ability) -> bool {
        self.abilities.contains(&ability)
    }

    /// The limits of the account.
    #[must_use]
    pub const fn limits(&self) -> &AccountLimits {
        &self.limits
    }
}
