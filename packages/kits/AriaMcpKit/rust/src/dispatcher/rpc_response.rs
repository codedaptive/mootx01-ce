use serving_lib::{json_value_from_serde_total, JSONRPCError, JSONRPCResponse, JsonValue};

pub(super) fn rpc_response(id: JsonValue, result: Result<serde_json::Value, JSONRPCError>) -> JSONRPCResponse {
    match result {
        Ok(result) => JSONRPCResponse::ok(id, json_value_from_serde_total(result)),
        Err(e) => JSONRPCResponse::failure(id, e),
    }
}
