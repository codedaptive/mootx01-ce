use serde_json::{Map, Value};

/// `value` as an object, or an empty object when it is not one.
pub(in crate::v2::write_confirmation) fn object(value: &Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}
