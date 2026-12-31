//! An in-memory provider for the fakes, and the kit rows every implementor of [`MessageProvider`] must pass.
//!
//! Pattern: Fake (Test Double) + Test Kit: [`FakeProvider`] keeps what it was asked to send and hands out what it was given;
//! [`check_provider`] runs the rows against any implementor of the port.

use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_interfaces::module::Refusal;

use crate::provider_refusal::{BAD_ADDRESS, BODY_EMPTY, BODY_TOO_LONG, RELAY_NOT_LINKED};
use crate::{
    Ability, AccountLimits, Address, AddressScheme, Capabilities, CredentialKind, FetchCursor,
    FetchWait, Fetched, Incoming, MessageProvider, OptInRecord, Outgoing, RelayOptIn, Sent,
    check_fetched, check_send,
};

/// A provider of the scheme `fake` that keeps everything in memory.
pub struct FakeProvider {
    capabilities: Capabilities,
    inbox: Vec<Incoming>,
    sent: Mutex<Vec<(Address, String)>>,
}

impl FakeProvider {
    /// A provider with these limits that gives `Send` and `Fetch` and holds `inbox` for the fetches.
    #[must_use]
    pub fn new(limits: AccountLimits, inbox: Vec<Incoming>) -> Self {
        let scheme = AddressScheme::parse("fake").expect("a scheme");
        Self {
            capabilities: Capabilities::new(
                scheme,
                CredentialKind::BotToken,
                vec![Ability::Send, Ability::Fetch],
                limits,
            ),
            inbox,
            sent: Mutex::new(Vec::new()),
        }
    }

    /// The same provider without the `Send` ability.
    #[must_use]
    pub fn without_send(mut self) -> Self {
        self.capabilities = Capabilities::new(
            self.capabilities.scheme().clone(),
            CredentialKind::BotToken,
            vec![Ability::Fetch],
            *self.capabilities.limits(),
        );
        self
    }

    /// What was sent so far: the target and the text.
    pub fn sent(&self) -> Vec<(Address, String)> {
        self.sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

#[async_trait]
impl MessageProvider for FakeProvider {
    fn capabilities(&self) -> Capabilities {
        self.capabilities.clone()
    }

    async fn check(&self) -> Result<(), Refusal> {
        Ok(())
    }

    async fn send(&self, to: &Address, message: &Outgoing) -> Result<Sent, Refusal> {
        check_send(&self.capabilities, to, message)?;
        let mut sent = self
            .sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        sent.push((to.clone(), message.text().to_owned()));
        Ok(Sent {
            id: sent.len().to_string(),
        })
    }

    async fn fetch(
        &self,
        after: Option<&FetchCursor>,
        _wait: FetchWait,
    ) -> Result<Fetched, Refusal> {
        let start = after
            .and_then(|cursor| cursor.as_str().parse::<usize>().ok())
            .unwrap_or(0)
            .min(self.inbox.len());
        let fetched = Fetched {
            items: self.inbox[start..].to_vec(),
            next: FetchCursor::from_opaque(self.inbox.len().to_string()),
        };
        check_fetched(&self.capabilities, &fetched)?;
        Ok(fetched)
    }
}

fn detail(result: Result<impl Sized, Refusal>) -> String {
    match result {
        Ok(_) => "ok".to_owned(),
        Err(refusal) => refusal.detail().to_owned(),
    }
}

/// The rows every provider passes. `target` is an address of the provider's own scheme; `foreign` is one of another scheme.
pub async fn check_provider(provider: &dyn MessageProvider, target: &Address, foreign: &Address) {
    let capabilities = provider.capabilities();
    assert_eq!(
        target.scheme(),
        capabilities.scheme(),
        "the target is of the provider's scheme"
    );
    assert!(
        provider.check().await.is_ok(),
        "check: the credential is valid"
    );
    if capabilities.can(Ability::Send) {
        assert!(
            provider.send(target, &Outgoing::own("hello")).await.is_ok(),
            "send: a plain text goes"
        );
        assert_eq!(
            detail(provider.send(target, &Outgoing::own("")).await),
            BODY_EMPTY,
            "send: an empty text is refused"
        );
        let long = "x".repeat(capabilities.limits().max_text_chars() + 1);
        assert_eq!(
            detail(provider.send(target, &Outgoing::own(long)).await),
            BODY_TOO_LONG,
            "send: a text over the limit is refused"
        );
        assert_eq!(
            detail(provider.send(foreign, &Outgoing::own("hello")).await),
            BAD_ADDRESS,
            "send: an address of another service is refused"
        );
        let original = Incoming {
            id: "1".to_owned(),
            conversation: foreign.clone(),
            from: foreign.clone(),
            text: "hello".to_owned(),
        };
        let proof = |to: &Address| {
            RelayOptIn::from_stored_record(OptInRecord::from_stored_row(
                foreign.clone(),
                foreign.clone(),
                to.clone(),
            ))
        };
        let relay = |from: &Incoming, to: &Address| Outgoing::relayed(from, proof(to));
        let refused = detail(provider.send(target, &relay(&original, foreign)).await);
        assert_eq!(
            refused, RELAY_NOT_LINKED,
            "send: a relay to a target the author did not link is refused"
        );
        let other = Incoming {
            from: target.clone(),
            ..original.clone()
        };
        let refused = detail(provider.send(target, &relay(&other, target)).await);
        assert_eq!(
            refused, RELAY_NOT_LINKED,
            "send: the opt-in of another author is refused"
        );
        let relayed = relay(&original, target);
        assert_eq!(
            relayed.text(),
            original.text,
            "send: a relay carries the original text and no other"
        );
        assert!(
            provider.send(target, &relayed).await.is_ok(),
            "send: a relay with the opt-in of this message to the linked target goes"
        );
    }
    if capabilities.can(Ability::Fetch) {
        let wait = FetchWait::bounded(Duration::from_secs(3600), capabilities.limits());
        assert!(
            wait.duration() <= capabilities.limits().max_fetch_wait(),
            "fetch: the wait is never above the limit of the account"
        );
        let first = provider
            .fetch(None, wait)
            .await
            .expect("fetch: the first fetch answers");
        let again = provider
            .fetch(Some(&first.next), wait)
            .await
            .expect("fetch: a fetch by the cursor answers");
        assert!(again.items.is_empty(), "fetch: nothing is given twice");
    }
}
