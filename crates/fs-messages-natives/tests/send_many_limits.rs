//! The limits of `message.send-many` are data (`data/limits.toml`): the recipients, the bytes of the list and the body, and the send budget
//! that `message.send` shares.

mod common;

use common::chat::{conversations, other, send_many};
use common::{world, world_with};
use fs_messages_natives::Limits;

#[test]
fn more_lines_than_the_limit_refuse_the_whole_command_and_the_limit_is_data() {
    let w = world();
    let list: Vec<String> = (0..101).map(|_| other()).collect();
    assert!(send_many(&w, &list.join("\n"), "hello").is_err());
    assert_eq!(conversations(&w).len(), 0);
    // the same list goes through when the data says so
    let mut limits = Limits::shipped();
    limits.max_recipients = 101;
    let w = world_with(&limits);
    assert_eq!(
        send_many(&w, &list.join("\n"), "hello").unwrap(),
        "message-sent-many"
    );
    // and a smaller bound refuses a smaller list
    let mut limits = Limits::shipped();
    limits.max_recipients = 2;
    let w = world_with(&limits);
    assert!(send_many(&w, &list[..3].join("\n"), "hello").is_err());
    assert_eq!(conversations(&w).len(), 0);
}

#[test]
fn the_bytes_of_the_body_and_of_the_list_are_bounded_by_data() {
    let mut limits = Limits::shipped();
    limits.max_body_bytes = 10;
    limits.max_list_bytes = 100;
    let w = world_with(&limits);
    assert!(send_many(&w, &other(), "12345678901").is_err());
    assert!(
        send_many(
            &w,
            &format!("{}\n{}\n{}", other(), other(), other()),
            "short"
        )
        .is_err()
    );
    assert_eq!(conversations(&w).len(), 0);
    assert!(send_many(&w, &other(), "1234567890").is_ok());
}

#[test]
fn a_spent_budget_refuses_the_whole_command_and_message_send_shares_it() {
    let mut limits = Limits::shipped();
    limits.max_messages_per_window = 3;
    let w = world_with(&limits);
    let list: Vec<String> = (0..4).map(|_| other()).collect();
    let refused = send_many(&w, &list.join("\n"), "hello").unwrap_err();
    assert!(refused.contains("message.send-rate-exceeded"), "{refused}");
    assert_eq!(conversations(&w).len(), 0, "nothing at all was done");
    // two deliveries spend two of three
    send_many(&w, &list[..2].join("\n"), "hello").unwrap();
    let (c, _) = conversations(&w).remove(0);
    // one message.send spends the third, the next one is refused
    w.run(
        "message.send",
        "Message",
        &[("conversation", &c), ("body", "third")],
    )
    .unwrap();
    let spent = w
        .run(
            "message.send",
            "Message",
            &[("conversation", &c), ("body", "fourth")],
        )
        .unwrap_err();
    assert!(format!("{spent:?}").contains("message.send-rate-exceeded"));
    assert!(send_many(&w, &other(), "hello").is_err());
}

#[test]
fn an_empty_list_and_an_empty_body_are_refused() {
    let w = world();
    assert!(send_many(&w, "\n \n", "hello").is_err());
    assert!(send_many(&w, &other(), "   ").is_err());
    assert_eq!(conversations(&w).len(), 0);
}

#[test]
fn two_commands_in_flight_at_once_cannot_spend_the_budget_twice() {
    let mut limits = Limits::shipped();
    limits.max_messages_per_window = 3;
    let w = world_with(&limits);
    let first = format!("{}\n{}", other(), other());
    let second = format!("{}\n{}", other(), other());
    let key = "message.send-many";
    let ask = |list: &str| {
        common::stamped(
            &w.owner,
            key,
            "Message",
            &[("recipients", list), ("body", "hello")],
            fs_kernel_interfaces::module::Actor::Person,
        )
    };
    let (a, b) = (ask(&first), ask(&second));
    let handler = fs_rpc::handled::Parts::handlers(&w.host)
        .get(key)
        .expect("a handler");
    // both commands are in flight on the one thread and meet at every await of the host
    let (ra, rb) = common::rt()
        .block_on(async { tokio::join!(handler.run(&w.unit, &a), handler.run(&w.unit, &b)) });
    assert_eq!(
        usize::from(ra.is_ok()) + usize::from(rb.is_ok()),
        1,
        "two commands of two lines each do not fit a budget of three: exactly one is carried"
    );
    assert_eq!(
        conversations(&w).len(),
        2,
        "only the carried command made conversations"
    );
}
