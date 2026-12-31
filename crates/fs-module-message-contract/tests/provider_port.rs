//! The provider port: the fake passes the kit, and the values keep their rules.
//!
//! Pattern: Test Kit run on its own fake, plus rows on the value objects.

use std::time::Duration;

use fs_module_message_contract::conformance::{FakeProvider, check_provider};
use fs_module_message_contract::provider_refusal::{ABILITY_MISSING, BAD_ADDRESS, BAD_LIMITS};
use fs_module_message_contract::{
    AccountLimits, Address, AddressScheme, FetchWait, Incoming, MessageProvider, Outgoing,
};

fn limits() -> AccountLimits {
    AccountLimits::new(
        10,
        Duration::from_secs(1),
        Duration::from_secs(5),
        Duration::from_secs(30),
    )
    .expect("limits")
}

fn address(scheme: &str, text: &str) -> Address {
    Address::new(AddressScheme::parse(scheme).expect("scheme"), text).expect("address")
}

fn incoming(text: &str) -> Incoming {
    Incoming {
        id: text.to_owned(),
        conversation: address("fake", "room"),
        from: address("fake", "someone"),
        text: text.to_owned(),
    }
}

#[tokio::test]
async fn the_fake_provider_passes_the_kit() {
    let fake = FakeProvider::new(limits(), vec![incoming("a"), incoming("b")]);
    check_provider(&fake, &address("fake", "room"), &address("other", "room")).await;
    assert_eq!(
        fake.sent().len(),
        2,
        "the plain text and the linked relay were sent, nothing else"
    );
}

#[tokio::test]
async fn a_provider_without_send_refuses_a_send_with_the_ability_word() {
    let fake = FakeProvider::new(limits(), Vec::new()).without_send();
    let refusal = fake
        .send(&address("fake", "room"), &Outgoing::own("hi"))
        .await
        .expect_err("refused");
    assert_eq!(refusal.detail(), ABILITY_MISSING);
}

#[test]
fn an_address_scheme_and_text_are_checked() {
    for bad in ["", "Upper", "has space", &"a".repeat(33)] {
        assert_eq!(
            AddressScheme::parse(bad).expect_err("refused").detail(),
            BAD_ADDRESS
        );
    }
    let scheme = AddressScheme::parse("matrix").expect("scheme");
    assert!(Address::new(scheme.clone(), "").is_err());
    assert!(Address::new(scheme.clone(), "a\nb").is_err());
    assert!(Address::new(scheme.clone(), &"x".repeat(513)).is_err());
    assert_eq!(
        Address::new(scheme, "!room:server")
            .expect("address")
            .to_string(),
        "matrix:!room:server"
    );
}

#[test]
fn limits_refuse_a_zero_bound_and_the_wait_is_cut_down_to_the_limit() {
    let zero = Duration::ZERO;
    let one = Duration::from_secs(1);
    assert_eq!(
        AccountLimits::new(0, one, one, one)
            .expect_err("refused")
            .detail(),
        BAD_LIMITS
    );
    assert!(AccountLimits::new(1, zero, one, one).is_err());
    assert!(AccountLimits::new(1, one, zero, one).is_err());
    assert!(
        AccountLimits::new(1, one, one, zero).is_ok(),
        "no fetch wait is a poll"
    );
    let account = limits();
    assert_eq!(
        FetchWait::bounded(Duration::from_secs(3600), &account).duration(),
        Duration::from_secs(30)
    );
    assert_eq!(
        FetchWait::bounded(Duration::from_secs(2), &account).duration(),
        Duration::from_secs(2)
    );
}

#[test]
fn a_retry_after_is_never_below_the_floor() {
    let account = limits();
    assert_eq!(
        account.retry_after(Duration::from_secs(1)),
        Duration::from_secs(5)
    );
    assert_eq!(
        account.retry_after(Duration::from_secs(60)),
        Duration::from_secs(60)
    );
}
