use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::invalid_scalar::invalid_scalar;
use super::required_value::required_value;
use super::v2_decode_result::V2DecodeResult;

pub fn required_bool(object: &BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<bool> {
    match required_value(object, key)? {
        JsonValue::Bool(value) => Ok(*value),
        _ => Err(invalid_scalar(key, "boolean")),
    }
}
