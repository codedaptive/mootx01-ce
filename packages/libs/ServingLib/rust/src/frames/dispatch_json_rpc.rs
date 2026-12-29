use super::json_value::JsonValue;
use super::jsonrpc_error::JSONRPCError;
use super::jsonrpc_error_code::JSONRPCErrorCode;
use super::jsonrpc_request::JSONRPCRequest;
use super::jsonrpc_response::JSONRPCResponse;
use crate::JSONRPCHandler;

pub fn dispatch_json_rpc(body: &[u8], handler: &dyn JSONRPCHandler) -> Option<JSONRPCResponse> {
    let parsed = match JsonValue::parse(body) {
        Ok(parsed) => parsed,
        Err(error) => return failure(JSONRPCErrorCode::PARSE_ERROR, format!("Parse error: {error}")),
    };
    let Some(rpc) = JSONRPCRequest::decode(&parsed) else {
        return failure(JSONRPCErrorCode::INVALID_REQUEST, "Invalid Request: malformed JSON-RPC envelope".into());
    };
    handler.handle(&rpc)
}

fn failure(code: i64, message: String) -> Option<JSONRPCResponse> {
    Some(JSONRPCResponse::failure(JsonValue::Null, JSONRPCError::new(code, message)))
}
