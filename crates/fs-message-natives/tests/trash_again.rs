//! A conversation whose memberships were refused is put in the trash again (no member, no sight, no leftover that anyone could reuse).
//! The store is a fake that refuses the memberships and remembers what was asked.

#![allow(clippy::unused_async_trait_impl)]

use std::cell::RefCell;

use fs_kernel_interfaces::module::Refusal;
use fs_message_natives::{ConversationStore, make_through};
use fs_record_words::Fields;

#[derive(Default)]
struct Fake {
    refuse_stays: bool,
    refuse_trash_is_silent: bool,
    made: RefCell<Vec<String>>,
    trashed: RefCell<Vec<String>>,
}

impl ConversationStore for Fake {
    async fn create_conversation(&self, fields: Fields) -> Result<String, Refusal> {
        assert_eq!(fields["createdBy"], ["ann"]);
        self.made.borrow_mut().push("c1".to_owned());
        Ok("c1".to_owned())
    }

    async fn create_stays(&self, stays: Vec<Fields>) -> Result<(), Refusal> {
        assert_eq!(stays.len(), 2);
        if self.refuse_stays {
            Err(Refusal::from_wire("forbidden", 403, "no stays", None))
        } else {
            Ok(())
        }
    }

    async fn trash_conversation(&self, id: &str) {
        if !self.refuse_trash_is_silent {
            self.trashed.borrow_mut().push(id.to_owned());
        }
    }
}

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

fn people() -> Vec<String> {
    vec!["ann".to_owned(), "bob".to_owned()]
}

#[test]
fn a_refused_memberships_write_puts_the_made_conversation_into_the_trash_again() {
    let store = Fake {
        refuse_stays: true,
        ..Fake::default()
    };
    let answer = rt().block_on(make_through(&store, "ann", people(), None, "now"));
    assert!(
        answer.is_err(),
        "the answer is the refusal of the memberships"
    );
    assert_eq!(*store.made.borrow(), ["c1"]);
    assert_eq!(*store.trashed.borrow(), ["c1"]);
}

#[test]
fn when_even_the_trash_is_refused_the_answer_is_still_the_refusal_of_the_memberships() {
    let store = Fake {
        refuse_stays: true,
        refuse_trash_is_silent: true,
        ..Fake::default()
    };
    let answer = rt().block_on(make_through(&store, "ann", people(), None, "now"));
    assert!(answer.is_err());
    assert_eq!(store.trashed.borrow().len(), 0, "nothing is retried");
}

#[test]
fn a_conversation_with_its_memberships_is_never_trashed() {
    let store = Fake::default();
    let id = rt()
        .block_on(make_through(&store, "ann", people(), None, "now"))
        .expect("made");
    assert_eq!(id, "c1");
    assert_eq!(store.trashed.borrow().len(), 0);
}
