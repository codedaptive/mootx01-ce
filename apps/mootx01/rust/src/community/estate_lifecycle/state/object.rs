//! `object`: the field map of a built state.

use serde_json::{Map, Value};

/// The fields of `value`; every builder passes an object, so any other value
/// is an empty map.
pub(super) fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

#[cfg(test)] #[path = "object_tests.rs"] mod tests;
