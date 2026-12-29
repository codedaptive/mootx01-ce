//! A field a lens row must carry.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

pub(super) fn required_field<'a>(
    row: &'a BTreeMap<String, JsonValue>,
    key: &str,
) -> Result<&'a JsonValue, ()> {
    row.get(key).ok_or(())
}
