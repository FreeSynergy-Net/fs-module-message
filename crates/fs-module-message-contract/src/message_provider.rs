//! [`MessageProvider`]: the port of a messaging service, and the rules every provider shares for a send.
//!
//! Pattern: Port + Template Method for the shared rules ([`check_send`], [`check_fetched`]): every service implements the four methods, and the same
//! rules (shape of the text, address of this service, relay linked, ability given) are applied by every service the same way, defined
//! once. The port is async like the other ports of this contract; a connection over the synchronous egress door runs the door call on
//! its own worker and the port stays the same. The fetch wait is bounded by the limits of the account (the door's own limit). No
//! credential crosses the port: a connection gets its secret as a lease for one call.

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;

use crate::provider_refusal::{
    ability_missing, bad_address, body_empty, body_too_long, fetched_refused, relay_not_linked,
};
use crate::{
    Ability, Address, Capabilities, FetchCursor, FetchWait, Fetched, Origin, Outgoing, Sent,
};

/// One account of a messaging service.
#[async_trait]
pub trait MessageProvider: Send + Sync {
    /// What the account can do, and its limits.
    fn capabilities(&self) -> Capabilities;

    /// Is the credential valid and the service reachable? Nothing is sent.
    async fn check(&self) -> Result<(), Refusal>;

    /// Sends a message. Every provider first runs [`check_send`].
    async fn send(&self, to: &Address, message: &Outgoing) -> Result<Sent, Refusal>;

    /// Fetches what arrived after `after` (`None`: from the start the service keeps), waiting at most `wait`.
    async fn fetch(&self, after: Option<&FetchCursor>, wait: FetchWait)
    -> Result<Fetched, Refusal>;
}

/// The rules of a send that hold for every service: the account gives `Send`, the target is of this service, the text is not empty and
/// not over the limit, and a relayed message goes only where its author linked it.
pub fn check_send(
    capabilities: &Capabilities,
    to: &Address,
    message: &Outgoing,
) -> Result<(), Refusal> {
    if !capabilities.can(Ability::Send) {
        return Err(ability_missing());
    }
    if to.scheme() != capabilities.scheme() {
        return Err(bad_address());
    }
    if message.text().is_empty() {
        return Err(body_empty());
    }
    if message.text().chars().count() > capabilities.limits().max_text_chars() {
        return Err(body_too_long());
    }
    if let Origin::Relayed(relay) = message.origin()
        && (relay.opt_in.target() != to
            || relay.opt_in.author() != &relay.author
            || relay.opt_in.source() != &relay.source)
    {
        return Err(relay_not_linked());
    }
    Ok(())
}

/// The rules of a fetch result that hold for every service, applied by every connection BEFORE it hands items up: not more items than
/// the limits of the account, every text within `max_text_chars`, no control character in an id, and every address of this service.
pub fn check_fetched(capabilities: &Capabilities, fetched: &Fetched) -> Result<(), Refusal> {
    let limits = capabilities.limits();
    if fetched.items.len() > limits.max_items_per_fetch() {
        return Err(fetched_refused());
    }
    let own = capabilities.scheme();
    for item in &fetched.items {
        let bad = item.text.chars().count() > limits.max_text_chars()
            || item.id.is_empty()
            || item.id.chars().any(char::is_control)
            || item.conversation.scheme() != own
            || item.from.scheme() != own;
        if bad {
            return Err(fetched_refused());
        }
    }
    Ok(())
}
