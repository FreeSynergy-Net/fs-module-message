#![cfg(feature = "test-support")]
//! The local provider: a provider that keeps everything in memory, so conversations and sends show without mail or Matrix.
//!
//! Pattern: Test Double kept as a public lib type (fake provider). Rows: it records what it was asked to send, hands out the
//! batches it was given once each, plans encryption by the keys it was told, and can be told to fail.

mod common;

use std::sync::Arc;

use common::{account, setup};
use fs_messages::{
    Encryption, Error, ExternalId, FetchBatch, Kind, LocalProvider, Messenger as _, Provider,
    RawMessage,
};

#[tokio::test]
async fn it_plans_by_the_keys_it_was_told() {
    let p = LocalProvider::new(Encryption::Megolm, &["a@example.org"]);
    let plan = p
        .encryption_plan(&["a@example.org".to_owned(), "b@example.org".to_owned()])
        .await
        .unwrap();
    assert_eq!(plan.encryption, Encryption::Megolm);
    assert_eq!(plan.missing_keys, ["b@example.org"]);
}

#[tokio::test]
async fn it_hands_out_a_queued_batch_once() {
    let p = LocalProvider::new(Encryption::Megolm, &[]);
    let batch = FetchBatch {
        messages: vec![RawMessage::new(
            ExternalId::new("uid", "m1"),
            ExternalId::new("thread", "t1"),
            Kind::Chat,
            "ada@example.org",
            "hello",
        )],
        ..FetchBatch::default()
    };
    p.queue(batch);
    assert_eq!(p.fetch(None).await.unwrap().messages.len(), 1);
    assert!(p.fetch(None).await.unwrap().messages.is_empty());
}

#[tokio::test]
async fn it_names_itself_and_says_what_it_can() {
    let p = LocalProvider::new(Encryption::Megolm, &[]);
    assert_eq!(p.kind().unwrap(), "local");
    assert!(p.capabilities().is_supported("encryption.plan"));
}

#[tokio::test]
async fn it_can_be_told_to_fail() {
    let p = LocalProvider::new(Encryption::Megolm, &[]);
    p.fail_sends(true);
    assert!(p.is_failing());
}

#[tokio::test]
async fn a_good_send_through_the_repo_is_recorded_and_a_failing_line_is_a_provider_error() {
    let (repo, _store) = setup().await;
    let me = account(&repo, "me@example.org").await;
    let provider = Arc::new(LocalProvider::new(Encryption::Mls, &["bob@example.org"]));
    repo.register_provider(me.id, provider.clone());
    let mut d = repo.compose(None).await.unwrap();
    d.set_recipients(vec!["bob@example.org".into()], vec![], vec![])
        .await
        .unwrap();
    d.set_text("hello".into(), "text/plain".into())
        .await
        .unwrap();
    d.send(None).await.expect("a send with a key goes out");
    assert_eq!(provider.sent_count(), 1);
    assert_eq!(provider.sent()[0].encryption(), Encryption::Mls);

    provider.fail_sends(true);
    let mut d = repo.compose(None).await.unwrap();
    d.set_recipients(vec!["bob@example.org".into()], vec![], vec![])
        .await
        .unwrap();
    d.set_text("again".into(), "text/plain".into())
        .await
        .unwrap();
    assert!(matches!(d.send(None).await, Err(Error::Provider(_))));
    assert_eq!(provider.sent_count(), 1, "the failed one was not recorded");
}
