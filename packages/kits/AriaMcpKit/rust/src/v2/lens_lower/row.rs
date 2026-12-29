//! A lens row from its fields.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

pub(super) fn row<const N: usize>(fields: [(&str, JsonValue); N]) -> BTreeMap<String, JsonValue> {
    fields
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}
