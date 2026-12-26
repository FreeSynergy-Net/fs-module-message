//! Ids of the sentences a person reads about encryption (ADR 0057). The sentences are not in the code: they are
//! text objects in `texts/en.mf2` (the default) and `texts/de.mf2` (the German translation), keyed by these ids.
//!
//! Pattern: none, allowed by section 2 (constants). Code never decides by comparing text, only by these values.

use crate::why_plain::{Remedy, WhyNot};

/// The id of the sentence that says why a message is not encrypted.
#[must_use]
pub fn why_not_id(why: WhyNot) -> &'static str {
    match why {
        WhyNot::NoKeyOfTheOtherSide => "message.why-not.no-key-of-the-other-side",
        WhyNot::AccountCannot => "message.why-not.account-cannot",
        WhyNot::OnTheWireOnly => "message.why-not.on-the-wire-only",
        WhyNot::NotKnown => "message.why-not.not-known",
    }
}

/// The id of the sentence that says what the person can do about it.
#[must_use]
pub fn remedy_id(remedy: Remedy) -> &'static str {
    match remedy {
        Remedy::ExchangeKeys => "message.remedy.exchange-keys",
        Remedy::ChooseOtherChannel => "message.remedy.choose-other-channel",
        Remedy::TurnOn => "message.remedy.turn-on",
        Remedy::Wait => "message.remedy.wait",
    }
}

/// Every reason, for the rows that check every id has its texts.
pub const ALL_WHY_NOT: [WhyNot; 4] = [
    WhyNot::NoKeyOfTheOtherSide,
    WhyNot::AccountCannot,
    WhyNot::OnTheWireOnly,
    WhyNot::NotKnown,
];

/// Every remedy, for the same rows.
pub const ALL_REMEDIES: [Remedy; 4] = [
    Remedy::ExchangeKeys,
    Remedy::ChooseOtherChannel,
    Remedy::TurnOn,
    Remedy::Wait,
];
