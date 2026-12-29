//! `blocked`: the state of a refused lifecycle call, with its reason code.

use serde_json::{json, Map, Value};

use super::object::object;

pub(crate) fn blocked(reason: &str) -> Map<String, Value> {
    object(json!({"state": "blocked", "reason": reason}))
}

#[cfg(test)] #[path = "blocked_tests.rs"] mod tests;
