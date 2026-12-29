//! A lens row value as `serde_json`.

use serving_lib::{to_sj, JsonValue};

pub(super) fn json_value(value: &JsonValue) -> Result<serde_json::Value, ()> {
    Ok(to_sj(value.clone()))
}
