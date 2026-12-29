//! Decode helpers several data-mobility requests share: the `topics` mode, an
//! optional array, and a required non-empty string.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, required_string, V2DecodeResult, V2InvalidArgument};

pub(super) fn topics_mode(o: &BTreeMap<String, JsonValue>) -> V2DecodeResult<String> {
    let value = optional_string(o, "topics")?.unwrap_or("cycle");
    if !["cycle", "now"].contains(&value) { return Err(V2InvalidArgument::new("$.topics", "topics must be cycle or now.")); }
    Ok(value.into())
}

pub(super) fn optional_array(o: &BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<Option<Vec<JsonValue>>> {
    match o.get(key) { None => Ok(None), Some(JsonValue::Array(values)) => Ok(Some(values.clone())), Some(_) => Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must be an array."))) }
}

/// A required string, trimmed, that must not be empty.
pub(super) fn text(o: &BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<String> {
    let value = required_string(o, key)?.trim();
    if value.is_empty() {
        return Err(V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must not be empty.")));
    }
    Ok(value.to_owned())
}
