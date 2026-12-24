//! The arguments of a command: text by path, nothing unknown, nothing twice (except where a word says a path may repeat).
//!
//! Pattern: Value Object (what a command was given, checked once at the edge).

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::{Invocation, Refusal, Value};

use crate::errors::bad;

/// What a command was given: each path once, or several times where the word allows it.
pub(crate) struct Given {
    each: BTreeMap<String, Vec<String>>,
}

impl Given {
    /// The arguments of `c`: `once` names the paths that may come once, `many` those that may repeat; every other path is refused.
    pub(crate) fn of(c: &Invocation, once: &[&str], many: &[&str]) -> Result<Self, Refusal> {
        let mut each: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for Value { path, text, .. } in &c.args {
            let repeats = many.contains(&path.as_str());
            if !repeats && !once.contains(&path.as_str()) {
                return Err(bad(format!("unknown argument {path:?}")));
            }
            let slot = each.entry(path.clone()).or_default();
            if !repeats && !slot.is_empty() {
                return Err(bad(format!("argument {path:?} given twice")));
            }
            slot.push(text.clone());
        }
        Ok(Self { each })
    }

    /// The one value of `path`, trimmed; `None` when it was not given or is empty.
    pub(crate) fn one(&self, path: &str) -> Option<&str> {
        self.each
            .get(path)
            .and_then(|v| v.first())
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
    }

    /// Every value of `path`, trimmed, the empty ones dropped.
    pub(crate) fn all(&self, path: &str) -> Vec<&str> {
        self.each
            .get(path)
            .map(|v| {
                v.iter()
                    .map(|t| t.trim())
                    .filter(|t| !t.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// A command about the set takes no record and no compare-and-set.
pub(crate) fn set_level(c: &Invocation) -> Result<(), Refusal> {
    if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
        return Err(bad(format!(
            "{} is about the set: `record` must be empty",
            c.command
        )));
    }
    no_expect(c)
}

/// Only a word that says so takes a compare-and-set: here none does.
pub(crate) fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expected_revision().is_some() {
        return Err(crate::errors::refuse(
            "unsupported",
            501,
            format!("{} takes no `expect`", c.command),
        ));
    }
    Ok(())
}
