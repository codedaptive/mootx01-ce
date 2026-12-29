use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

#[cfg_attr(not(feature = "amk-community-hook"), allow(dead_code))]
pub(super) fn lane_json_value(value: serde_json::Value) -> Result<JsonValue, JSONRPCError> {
    JsonValue::try_from(value).map_err(|error| JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, error.to_string()))
}

#[cfg(test)] #[path = "lane_json_value_tests.rs"] mod tests;
