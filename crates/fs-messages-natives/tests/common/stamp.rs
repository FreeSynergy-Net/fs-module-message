//! The commands of the rows, stamped as the door stamps them: a person's connection, or an AI seat started by that person.

use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::{Command, CommandKey, KindName, Stamped};
use fs_kernel_types::{CheckedName as _, PersonRef, Utc};

static TICK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

pub fn context(who: &PersonRef, actor: Actor) -> Context {
    let caller = Caller::Connection(fs_kernel_way::Caller::made_up("1000", None));
    Context::from_connection(caller, actor, who.clone())
}

pub fn stamped(
    who: &PersonRef,
    key: &str,
    object: &str,
    args: &[(&str, &str)],
    actor: Actor,
) -> Stamped {
    let mut c = Command::new(
        KindName::parse(object).unwrap(),
        "Create",
        &CommandKey::parse(key).unwrap(),
    );
    for (path, text) in args {
        c = c.arg(path, text);
    }
    c.stamped_by_connection(
        context(who, actor),
        Utc::from_millis(
            1_700_000_000_000 + TICK.fetch_add(1000, std::sync::atomic::Ordering::SeqCst),
        ),
    )
}

/// A command stamped as an AI seat of `who` sent it (the door's stamp `Ai`; the person is the one who started the seat).
pub fn stamped_ai(who: &PersonRef, key: &str, object: &str, args: &[(&str, &str)]) -> Stamped {
    let mut c = Command::new(
        KindName::parse(object).unwrap(),
        "Create",
        &CommandKey::parse(key).unwrap(),
    );
    for (path, text) in args {
        c = c.arg(path, text);
    }
    c.stamped_by_connection(
        context(who, Actor::Bot).started_by(fs_kernel_interfaces::module::Initiator::Ai),
        Utc::from_millis(
            1_700_000_000_000 + TICK.fetch_add(1000, std::sync::atomic::Ordering::SeqCst),
        ),
    )
}
