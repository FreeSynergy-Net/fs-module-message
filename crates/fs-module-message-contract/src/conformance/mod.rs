//! The conformance kit for the traits of this contract, and an in-memory fake that passes it.
//!
//! Pattern: Test Kit (one `check` function per trait): every implementor runs the kit on itself. Behind the
//! feature `conformance`.

#![allow(clippy::missing_panics_doc)] // a kit panics by design, naming the rule that broke

mod attach_kit;
mod fake;
mod fake_module;
mod fake_provider;
mod fake_writes;
mod kit;

pub use attach_kit::{AttachHarness, check_attach};
pub use fake::{FakeGuard, FakeLookup, FakeMessages};
pub use fake_module::{FakeHarness, FakeModule, LeakyModule};
pub use fake_provider::{FakeProvider, check_provider};
pub use fake_writes::{FakeWrites, check_writes};
pub use kit::{check_guard, check_lookup, check_reads};
