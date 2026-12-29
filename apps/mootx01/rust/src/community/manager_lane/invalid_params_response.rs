use serde_json::Value;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JSONRPCResponse, JsonValue};

use super::lane_json_value::lane_json_value;

#[cfg_attr(not(feature = "amk-community-hook"), allow(dead_code))]
pub(super) fn invalid_params_response(id: &Value, message: &str) -> JSONRPCResponse {
    match lane_json_value(id.clone()) {
        Ok(wire_id) => JSONRPCResponse::failure(wire_id, JSONRPCError::new(JSONRPCErrorCode::INVALID_PARAMS, message)),
        Err(error) => JSONRPCResponse::failure(JsonValue::Null, error),
    }
}

#[cfg(test)] #[path = "invalid_params_response_tests.rs"] mod tests;
