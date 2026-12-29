//! Shared readers of the `moot_estate_status` result and its empty argument map.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub(super) fn status_data(result: &serde_json::Value) -> &serde_json::Value {
    &result["structuredContent"]["data"]
}

pub(super) fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

pub(super) fn empty_args() -> BTreeMap<String, JsonValue> {
    BTreeMap::new()
}
