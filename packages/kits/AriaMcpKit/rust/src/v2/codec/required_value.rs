use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::missing::missing;
use super::v2_decode_result::V2DecodeResult;

/// The value of a required argument; null counts as missing.
pub(super) fn required_value<'a>(object: &'a BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<&'a JsonValue> {
    match object.get(key) {
        None | Some(JsonValue::Null) => Err(missing(key)),
        Some(value) => Ok(value),
    }
}
