use super::json_value::JsonValue;
use super::jsonrpc_error::JSONRPCError;
use super::jsonrpc_response::JSONRPCResponse;
use super::response_payload::ResponsePayload;

impl JSONRPCResponse {
    pub fn ok(id: JsonValue, result: JsonValue) -> Self {
        JSONRPCResponse { id, payload: ResponsePayload::Result(result) }
    }

    pub fn failure(id: JsonValue, error: JSONRPCError) -> Self {
        JSONRPCResponse { id, payload: ResponsePayload::Error(error) }
    }
}
