use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::invalid_scalar::invalid_scalar;
use super::v2_decode_result::V2DecodeResult;

pub fn optional_bool(object: &BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<Option<bool>> {
    match object.get(key) {
        None => Ok(None),
        Some(JsonValue::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(invalid_scalar(key, "boolean")),
    }
}
