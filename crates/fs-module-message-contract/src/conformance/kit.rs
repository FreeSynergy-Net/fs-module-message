//! The rules every implementor of the traits must keep.
//!
//! Pattern: Test Kit: each function takes an implementor (and what it needs to know about it) and panics with the
//! rule that broke.

use fs_objects::ObjectId;

use crate::{
    EngineGuard, MessageReads, ReportGate, SenderKind, SenderLookup, SenderName, ToolCallDecision,
};

/// Rules of [`MessageReads`]. `known` is a conversation the implementor holds, with any number of messages.
///
/// - A second `claim` while the first lease lives is refused; after the lease is dropped a claim works again.
/// - `entries` of a conversation that is not there is refused.
/// - Following `next` ends, and a message is never on two pages.
pub async fn check_reads(reads: &dyn MessageReads, known: ObjectId) {
    let first = reads.claim().expect("the first claim must work");
    assert!(
        reads.claim().is_err(),
        "a second claim must be refused while the lease lives"
    );
    drop(first);
    drop(
        reads
            .claim()
            .expect("a claim must work again after the lease is dropped"),
    );

    assert!(
        reads.entries(ObjectId::new(), None).await.is_err(),
        "entries of an unknown conversation must be refused"
    );

    let mut seen = Vec::new();
    let mut after = None;
    for _ in 0..10_000 {
        let page = reads
            .entries(known, after.as_ref())
            .await
            .expect("a known conversation reads");
        for item in &page.items {
            assert!(
                !seen.contains(&item.message),
                "a message must not be on two pages"
            );
            seen.push(item.message);
        }
        match page.next {
            Some(next) => after = Some(next),
            None => return,
        }
    }
    panic!("paging must end");
}

/// Rule of [`SenderLookup`]: a sender it does not know is `Unknown`, never a guess.
pub async fn check_lookup(lookup: &dyn SenderLookup, unknown_sender: &SenderName) {
    assert_eq!(
        lookup.sender_kind(unknown_sender).await,
        SenderKind::Unknown
    );
}

/// Rules of [`EngineGuard`]: an empty decision is refused, and a sender that is not named is never let through
/// by `open_for_reports` when the guard says it is shut (`shut_sender` is one the implementor treats as shut).
pub async fn check_guard(guard: &dyn EngineGuard, shut_sender: &SenderName) {
    let refused = guard
        .decide(
            ObjectId::new(),
            ObjectId::new(),
            ToolCallDecision::default(),
        )
        .await;
    assert!(refused.is_err(), "an empty decision must be refused");
    assert_eq!(
        guard.open_for_reports(shut_sender).await,
        ReportGate::Shut,
        "in doubt shut"
    );
}
