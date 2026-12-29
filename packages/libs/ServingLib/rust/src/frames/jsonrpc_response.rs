use super::json_value::JsonValue;
use super::response_payload::ResponsePayload;

#[derive(Debug, Clone, PartialEq)]
pub struct JSONRPCResponse {
    pub id: JsonValue,
    pub payload: ResponsePayload,
}
