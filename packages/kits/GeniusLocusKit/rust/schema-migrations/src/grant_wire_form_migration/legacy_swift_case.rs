// A legacy Swift row's case name and payload, shared by the scope and lifetime conversions.

use serde_json::Value;

/// A legacy Swift row's case name and payload object: a top-level object with
/// one key and an object value, as Swift's synthesized enum `Codable` wrote it.
pub(super) fn legacy_swift_case(text: &str) -> Option<(String, serde_json::Map<String, Value>)> {
    let Value::Object(object) = serde_json::from_str::<Value>(text).ok()? else { return None };
    if object.len() != 1 {
        return None;
    }
    let (case, payload) = object.into_iter().next()?;
    let Value::Object(payload) = payload else { return None };
    Some((case, payload))
}
