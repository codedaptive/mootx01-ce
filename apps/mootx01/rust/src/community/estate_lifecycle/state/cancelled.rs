//! `cancelled`: the state of a cancelled operation.

use serde_json::{json, Map, Value};

use super::object::object;

pub(crate) fn cancelled(resumable: bool) -> Map<String, Value> {
    object(json!({"state": "cancelled", "resumable": resumable}))
}

#[cfg(test)] #[path = "cancelled_tests.rs"] mod tests;
