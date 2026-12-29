//! A string field a lens row must carry.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::required_field;

pub(super) fn string_field<'a>(row: &'a BTreeMap<String, JsonValue>, key: &str) -> Result<&'a str, ()> {
    match required_field(row, key)? {
        JsonValue::String(value) => Ok(value),
        _ => Err(()),
    }
}
