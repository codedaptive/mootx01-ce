use std::collections::BTreeMap;

use uuid::Uuid;

use serving_lib::JsonValue;

use super::argument_path::argument_path;
use super::decode_uuid::decode_uuid;
use super::optional_string::optional_string;
use super::v2_decode_result::V2DecodeResult;

pub fn optional_uuid(
    object: &BTreeMap<String, JsonValue>,
    key: &str,
) -> V2DecodeResult<Option<Uuid>> {
    optional_string(object, key)?.map(|value| decode_uuid(value, &argument_path(key))).transpose()
}
