//! `corrupt`: the state of an estate that failed to open.

use serde_json::{json, Map, Value};

use super::object::object;
use crate::community::estate_lifecycle::EstateOpenFailure;

/// Corrupt, with the one recovery choice Community offers.
pub(crate) fn corrupt(estate: Value, failure: EstateOpenFailure) -> Map<String, Value> {
    object(json!({
        "state": "corrupt",
        "estate": estate,
        "diagnosis": failure.diagnosis(),
        "choices": [{
            "id": "restore-last-good",
            "title": "Restore last verified snapshot",
            "consequence": "Replaces damaged canonical state with the last verified snapshot.",
            "isDestructive": true,
        }],
    }))
}

#[cfg(test)] #[path = "corrupt_tests.rs"] mod tests;
