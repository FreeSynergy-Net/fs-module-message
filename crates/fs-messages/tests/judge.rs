//! Kit rows of the send judge (in-box route, joint answer of the advisors, 23.12.2026).

use async_trait::async_trait;
use fs_messages::{
    Encryption, EncryptionPlan, Error, Judgement, LocalDirectory, Locality, NoLocals, Refusal,
    judge, split,
};

struct Box_(&'static [&'static str]);

#[async_trait]
impl LocalDirectory for Box_ {
    async fn locality(&self, address: &str) -> Locality {
        if self.0.contains(&address) {
            Locality::Local
        } else {
            Locality::Elsewhere
        }
    }
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(ToString::to_string).collect()
}

fn plan(encryption: Encryption, missing: &[&str]) -> EncryptionPlan {
    EncryptionPlan {
        encryption,
        missing_keys: s(missing),
    }
}

#[tokio::test]
async fn all_local_passes_without_any_provider_plan() {
    let (local, remote) = split(&Box_(&["b", "c"]), &s(&["b", "c"])).await;
    // The provider reports `none` honestly: it is never asked about local recipients.
    let verdict = judge(local, remote, &plan(Encryption::None, &[])).unwrap();
    assert_eq!(
        verdict,
        Judgement {
            local: s(&["b", "c"]),
            remote: vec![]
        }
    );
}

#[tokio::test]
async fn nobody_is_local_by_default_and_the_wire_gate_judges() {
    let (local, remote) = split(&NoLocals, &s(&["b"])).await;
    assert_eq!(local, Vec::<String>::new());
    let refused = judge(local, remote, &plan(Encryption::None, &[])).unwrap_err();
    assert!(
        matches!(refused, Error::SendRefused(r) if r[0].reason == Refusal::NotEndToEnd(Encryption::None))
    );
}

#[tokio::test]
async fn a_remote_recipient_with_a_provider_reporting_none_refuses_the_whole_send() {
    let (local, remote) = split(&Box_(&["b"]), &s(&["b", "far@example.org"])).await;
    let err = judge(local, remote, &plan(Encryption::None, &[])).unwrap_err();
    let Error::SendRefused(refused) = err else {
        panic!("{err:?}")
    };
    // The local recipient is not named: only the refused one is, and nothing is delivered to anybody.
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].recipient, "far@example.org");
}

#[tokio::test]
async fn a_mixed_send_is_judged_per_recipient_and_names_each_refused_one() {
    let (local, remote) = split(&Box_(&["b"]), &s(&["b", "x", "y"])).await;
    let err = judge(local, remote, &plan(Encryption::Megolm, &["y"])).unwrap_err();
    let Error::SendRefused(refused) = err else {
        panic!("{err:?}")
    };
    assert_eq!(refused.len(), 1);
    assert_eq!(
        (refused[0].recipient.as_str(), &refused[0].reason),
        ("y", &Refusal::NoKey)
    );
}

#[tokio::test]
async fn a_mixed_send_passes_when_every_remote_has_a_way() {
    let (local, remote) = split(&Box_(&["b"]), &s(&["b", "x"])).await;
    let verdict = judge(local, remote, &plan(Encryption::Megolm, &[])).unwrap();
    assert_eq!((verdict.local, verdict.remote), (s(&["b"]), s(&["x"])));
}

#[tokio::test]
async fn no_recipient_is_no_send() {
    assert!(matches!(
        judge(vec![], vec![], &plan(Encryption::Megolm, &[])),
        Err(Error::Invalid(_))
    ));
}

#[test]
fn every_refusal_has_a_text_word() {
    assert_eq!(Refusal::NoKey.word(), "message.refused.no-key");
    assert_eq!(
        Refusal::NotEndToEnd(Encryption::Unknown).word(),
        "message.refused.not-end-to-end"
    );
}
