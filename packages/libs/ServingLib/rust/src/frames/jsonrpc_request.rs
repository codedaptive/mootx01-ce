use super::json_value::JsonValue;

#[derive(Debug, Clone, PartialEq)]
pub struct JSONRPCRequest {
    pub jsonrpc: String,
    pub id: Option<JsonValue>,
    pub method: String,
    pub params: Option<JsonValue>,
}
