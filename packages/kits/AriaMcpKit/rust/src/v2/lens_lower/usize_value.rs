//! A count as a JSON integer.

use serving_lib::JsonValue;

pub(super) fn usize_value(value: usize) -> Result<JsonValue, ()> {
    i64::try_from(value).map(JsonValue::Integer).map_err(|_| ())
}
