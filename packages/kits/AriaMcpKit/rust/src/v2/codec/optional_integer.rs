use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::invalid_scalar::invalid_scalar;
use super::v2_decode_result::V2DecodeResult;

pub fn optional_integer(
    object: &BTreeMap<String, JsonValue>,
    key: &str,
) -> V2DecodeResult<Option<i64>> {
    match object.get(key) {
        None => Ok(None),
        Some(value) => value.as_i64().map(Some).ok_or_else(|| invalid_scalar(key, "integer")),
    }
}
