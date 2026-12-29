//! `exact_json_fields`: a request body read as a JSON object with exactly
//! the named keys.

use serde_json::{Map, Value};

/// The body's fields when it parses as a JSON object whose keys are exactly
/// `names`, no more and no fewer; `None` otherwise.
pub(super) fn exact_json_fields(body: &[u8], names: &[&str]) -> Option<Map<String, Value>> {
    let Ok(Value::Object(fields)) = serde_json::from_slice(body) else { return None };
    (fields.len() == names.len() && names.iter().all(|name| fields.contains_key(*name))).then_some(fields)
}

#[cfg(test)] #[path = "exact_json_fields_tests.rs"] mod tests;
