//! [`Address`]: where a message goes or comes from, as one value for every service.
//!
//! Pattern: Value Object with a checked scheme. The scheme names the service in lowercase (`telegram`, `matrix`, `xmpp`, `irc`,
//! `activitypub`); the text is the service's own address (a chat id, a room id, a JID, `nick@network`, an actor). Only the crate of the
//! service reads the text; the contract checks the shape and nothing more. No secret is ever part of an address.

use std::fmt;

use fs_kernel_interfaces::module::Refusal;

use crate::provider_refusal::bad_address;

const MAX_SCHEME: usize = 32;
const MAX_TEXT: usize = 512;

/// The name of a service in an address: 1 to 32 characters of `a-z`, `0-9` and `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AddressScheme(String);

impl AddressScheme {
    /// Checks the shape of a scheme.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let valid = !text.is_empty()
            && text.len() <= MAX_SCHEME
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(bad_address())
        }
    }

    /// The scheme as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A place a message goes to or comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    scheme: AddressScheme,
    text: String,
}

impl Address {
    /// An address of `scheme`: 1 to 512 characters, no control character.
    pub fn new(scheme: AddressScheme, text: &str) -> Result<Self, Refusal> {
        if text.is_empty() || text.chars().count() > MAX_TEXT || text.chars().any(char::is_control)
        {
            return Err(bad_address());
        }
        Ok(Self {
            scheme,
            text: text.to_owned(),
        })
    }

    /// The service this address belongs to.
    #[must_use]
    pub const fn scheme(&self) -> &AddressScheme {
        &self.scheme
    }

    /// The service's own text of the address.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.scheme.as_str(), self.text)
    }
}
