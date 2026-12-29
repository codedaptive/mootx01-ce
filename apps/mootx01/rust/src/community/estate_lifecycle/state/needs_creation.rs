//! `needs_creation`: the state of a layout with no estate database.

use serde_json::{json, Map, Value};

use super::object::object;

pub(crate) fn needs_creation() -> Map<String, Value> {
    object(json!({"state": "needsCreation"}))
}

#[cfg(test)] #[path = "needs_creation_tests.rs"] mod tests;
