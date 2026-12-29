use std::collections::BTreeMap;

use uuid::Uuid;

use serving_lib::JsonValue;

use super::argument_path::argument_path;
use super::decode_uuid::decode_uuid;
use super::required_string::required_string;
use super::v2_decode_result::V2DecodeResult;

pub fn required_uuid(object: &BTreeMap<String, JsonValue>, key: &str) -> V2DecodeResult<Uuid> {
    let value = required_string(object, key)?;
    decode_uuid(value, &argument_path(key))
}
