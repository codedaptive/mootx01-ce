//! Decodes a JSON object into a typed body the way Swift's `JSONDecoder` decodes a struct.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// `T` from `bytes` when they are one JSON object with `T`'s fields; extra fields are
/// ignored. None for anything else, a JSON array included: serde would read an array as a
/// struct's fields in order, and Swift does not.
pub(crate) fn decode_json_object<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    let object = serde_json::from_slice::<Map<String, Value>>(bytes).ok()?;
    serde_json::from_value(Value::Object(object)).ok()
}
