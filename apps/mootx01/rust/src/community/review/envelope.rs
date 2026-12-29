//! `envelope`: the review's MCP answer around an outcome object.

use serde_json::{Map, Value};

use crate::community::contract::mcp_envelope;

/// Every caller passes a `json!` object literal, so the default never applies.
pub(super) fn envelope(state: Value) -> Value {
    mcp_envelope(match state {
        Value::Object(map) => map,
        _ => Map::new(),
    })
}

#[cfg(test)] #[path = "envelope_tests.rs"] mod tests;
