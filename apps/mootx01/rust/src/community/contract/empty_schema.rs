//! `empty_schema`: the input schema of a tool that takes no arguments.

use serde_json::{json, Value};

/// An object schema with no properties and no others allowed.
pub(crate) fn empty_schema() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

#[cfg(test)] #[path = "empty_schema_tests.rs"] mod tests;
