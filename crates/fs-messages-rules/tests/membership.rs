//! Kit rows of the participant rules (advisors 23.12.2026: M2 creator removes, M3 no edit after a remote copy, M4 history from the join).
use chrono::{DateTime, TimeZone, Utc};
use fs_kernel_decision::{Decide, Ruling};
use fs_messages_rules::{
    Allowed, MayAdd, MayEdit, MayRemove, Member, Refusal, Removal, Seen, Visibility,
};

fn t(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 12, 0, 0).unwrap()
}

fn stay(from: u32, to: Option<u32>, shared: bool) -> Member<&'static str> {
    Member {
        person: "p",
        joined_at: t(from),
        left_at: to.map(t),
        shared_history: shared,
    }
}

fn sees(stays: Vec<Member<&'static str>>, day: u32) -> bool {
    Visibility::of(stays).decide(&t(day)) == Ruling::Yes(Seen)
}

#[test]
fn a_member_reads_from_the_join_on() {
    assert!(sees(vec![stay(5, None, false)], 6));
    assert!(sees(vec![stay(5, None, false)], 5));
}

#[test]
fn a_late_joiner_does_not_see_older_messages_and_the_no_says_why() {
    let v = Visibility::of(vec![stay(5, None, false)]);
    assert_eq!(v.decide(&t(4)), Ruling::No(Refusal::NOT_SEEN));
}

#[test]
fn shared_history_opens_what_was_written_before_the_join() {
    assert!(sees(vec![stay(5, None, true)], 4));
}

#[test]
fn a_re_added_person_does_not_see_the_gap() {
    let m = || vec![stay(1, Some(3), false), stay(7, None, false)];
    assert!(sees(m(), 2));
    assert!(!sees(m(), 5));
    assert!(sees(m(), 8));
}

#[test]
fn shared_history_of_a_re_add_does_not_reopen_the_gap_nor_the_time_before_the_first_join() {
    let m = || vec![stay(3, Some(5), false), stay(8, None, true)];
    assert!(!sees(m(), 6));
    assert!(!sees(m(), 2));
}

#[test]
fn nobody_sees_after_leaving_or_without_a_stay() {
    assert!(!sees(vec![stay(1, Some(3), false)], 4));
    assert!(!sees(vec![], 4));
}

#[test]
fn anyone_may_leave_but_only_the_creator_removes_somebody_else() {
    let rule = MayRemove::started_by("a");
    assert_eq!(
        rule.decide(&Removal {
            actor: &"b",
            target: &"b"
        }),
        Ruling::Yes(Allowed)
    );
    assert_eq!(
        rule.decide(&Removal {
            actor: &"a",
            target: &"b"
        }),
        Ruling::Yes(Allowed)
    );
    assert_eq!(
        rule.decide(&Removal {
            actor: &"c",
            target: &"b"
        }),
        Ruling::No(Refusal::NOT_THE_CREATOR)
    );
}

#[test]
fn only_somebody_who_is_in_adds() {
    let rule = MayAdd::among(vec!["a", "b"]);
    assert_eq!(rule.decide(&"a"), Ruling::Yes(Allowed));
    assert_eq!(
        rule.decide(&"z"),
        Ruling::No(Refusal::NOT_IN_THE_CONVERSATION)
    );
}

#[test]
fn a_message_is_edited_by_its_author_only_and_not_after_a_remote_copy() {
    assert_eq!(MayEdit::of("a", false).decide(&"a"), Ruling::Yes(Allowed));
    assert_eq!(
        MayEdit::of("a", false).decide(&"b"),
        Ruling::No(Refusal::NOT_THE_AUTHOR)
    );
    assert_eq!(
        MayEdit::of("a", true).decide(&"a"),
        Ruling::No(Refusal::REACHED_REMOTE)
    );
}

#[test]
fn an_untitled_conversation_of_exactly_the_two_is_reused_and_nothing_else() {
    use fs_messages_rules::{Existing, Reuse, ReusePair};
    let rule = ReusePair::of("a", "b");
    let pair = |title: Option<&str>, now_in: Vec<&'static str>| Existing {
        title: title.map(String::from),
        now_in,
    };
    assert_eq!(rule.decide(&pair(None, vec!["b", "a"])), Ruling::Yes(Reuse));
    assert_eq!(
        rule.decide(&pair(Some("Trip"), vec!["a", "b"])),
        Ruling::Nothing
    );
    assert_eq!(
        rule.decide(&pair(None, vec!["a", "b", "c"])),
        Ruling::Nothing
    );
    assert_eq!(rule.decide(&pair(None, vec!["a", "c"])), Ruling::Nothing);
}

#[test]
fn the_millisecond_form_decides_like_the_dated_form_and_an_odd_time_is_not_seen() {
    let ms = |day: u32| t(day).timestamp_millis();
    let late = Member::from_millis("p", ms(10), None, false).expect("a stay");
    let rule = Visibility::of(vec![late]);
    assert!(rule.sees_at_millis(ms(11)));
    assert!(!rule.sees_at_millis(ms(9)));
    let shared = Member::from_millis("p", ms(10), None, true).expect("a stay");
    assert!(Visibility::of(vec![shared]).sees_at_millis(ms(9)));
    let left = Member::from_millis("p", ms(10), Some(ms(12)), false).expect("a stay");
    assert!(!Visibility::of(vec![left]).sees_at_millis(ms(13)));
    // a time that is no time: no stay, and a message with no time is not seen
    assert!(Member::from_millis("p", i64::MAX, None, false).is_none());
    assert!(!rule.sees_at_millis(i64::MAX));
}
