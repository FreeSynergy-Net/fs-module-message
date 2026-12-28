//! The gate of an AI seat: with no gate attached every ask is refused (fail closed), a refusal and a question that needs a person both
//! stop the word, and only an allow lets it go on. The guard that answers is wired from outside.

#![allow(clippy::result_large_err)]

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_messages_natives::{AiCheck, AiGate, AiVerdict};

/// One ask the guard saw: the profile, the capability and the arguments.
type Asked = (String, String, Vec<(String, String)>);

struct Says {
    verdict: AiVerdict,
    asked: Mutex<Vec<Asked>>,
}

impl Says {
    fn new(verdict: AiVerdict) -> Arc<Self> {
        Arc::new(Self {
            verdict,
            asked: Mutex::new(Vec::new()),
        })
    }
}

#[async_trait]
impl AiCheck for Says {
    async fn check(
        &self,
        profile: &str,
        capability: &str,
        arguments: &[(String, String)],
    ) -> AiVerdict {
        self.asked.lock().unwrap().push((
            profile.to_owned(),
            capability.to_owned(),
            arguments.to_vec(),
        ));
        self.verdict.clone()
    }
}

fn args() -> Vec<(String, String)> {
    vec![("body".to_owned(), "hello".to_owned())]
}

fn ask(gate: &AiGate) -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(gate.ask("helper", "message.send", &args()))
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn with_no_gate_every_ask_is_refused() {
    let refused = ask(&AiGate::none()).unwrap_err();
    assert!(refused.contains("message.ai-gate-missing"), "{refused}");
    assert!(ask(&AiGate::default()).is_err(), "the default gate is shut");
}

#[test]
fn a_refusal_of_the_guard_refuses_the_ask_with_its_code() {
    let says = Says::new(AiVerdict::Refuse("stopped".to_owned()));
    let refused = ask(&AiGate::attached(says)).unwrap_err();
    assert!(refused.contains("message.ai-refused: stopped"), "{refused}");
}

#[test]
fn a_question_for_a_person_refuses_the_ask_for_now() {
    let says = Says::new(AiVerdict::Ask);
    let refused = ask(&AiGate::attached(says)).unwrap_err();
    assert!(refused.contains("message.ai-needs-answer"), "{refused}");
}

#[test]
fn an_allow_lets_the_word_go_on_and_the_guard_saw_the_call() {
    let says = Says::new(AiVerdict::Allow);
    assert!(ask(&AiGate::attached(Arc::clone(&says) as Arc<dyn AiCheck>)).is_ok());
    let asked = says.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, "helper");
    assert_eq!(asked[0].1, "message.send");
    assert_eq!(asked[0].2, args());
}
