use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::invalid_scalar::invalid_scalar;
use super::required_value::required_value;
use super::v2_decode_result::V2DecodeResult;

pub fn required_string<'a>(
    object: &'a BTreeMap<String, JsonValue>,
    key: &str,
) -> V2DecodeResult<&'a str> {
    match required_value(object, key)? {
        JsonValue::String(value) => Ok(value),
        _ => Err(invalid_scalar(key, "string")),
    }
}
