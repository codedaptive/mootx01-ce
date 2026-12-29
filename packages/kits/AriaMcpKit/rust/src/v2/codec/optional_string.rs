use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::invalid_scalar::invalid_scalar;
use super::v2_decode_result::V2DecodeResult;

pub fn optional_string<'a>(
    object: &'a BTreeMap<String, JsonValue>,
    key: &str,
) -> V2DecodeResult<Option<&'a str>> {
    match object.get(key) {
        None => Ok(None),
        Some(JsonValue::String(value)) => Ok(Some(value)),
        Some(_) => Err(invalid_scalar(key, "string")),
    }
}
