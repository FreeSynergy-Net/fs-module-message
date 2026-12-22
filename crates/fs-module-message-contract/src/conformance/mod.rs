//! The conformance kit for the traits of this contract, and an in-memory fake that passes it.
//!
//! Pattern: Test Kit (one `check` function per trait): every implementor runs the kit on itself. Behind the
//! feature `conformance`.

mod fake;
mod kit;

pub use fake::{FakeGuard, FakeLookup, FakeMessages};
pub use kit::{check_guard, check_lookup, check_reads};
