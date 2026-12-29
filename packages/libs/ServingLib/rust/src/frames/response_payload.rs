use super::json_value::JsonValue;
use super::jsonrpc_error::JSONRPCError;

#[derive(Debug, Clone, PartialEq)]
pub enum ResponsePayload {
    Result(JsonValue),
    Error(JSONRPCError),
}
