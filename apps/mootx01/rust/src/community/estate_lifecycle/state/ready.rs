//! `ready`: the state of an open estate, with its receipt.

use serde_json::{json, Map, Value};

use super::object::object;

pub(crate) fn ready(estate: Value, receipt_id: &str) -> Map<String, Value> {
    object(json!({"state": "ready", "receipt": {"estate": estate, "receiptID": receipt_id}}))
}

#[cfg(test)] #[path = "ready_tests.rs"] mod tests;
