use super::json_value::JsonValue;
use super::jsonrpc_request::JSONRPCRequest;

impl JSONRPCRequest {
    pub fn is_notification(&self) -> bool {
        self.id.is_none()
    }

    pub fn decode(value: &JsonValue) -> Option<JSONRPCRequest> {
        let object = value.as_object()?;
        let jsonrpc = object.get("jsonrpc")?.as_str().filter(|v| *v == "2.0")?;
        let method = object.get("method")?.as_str()?;
        Some(JSONRPCRequest {
            jsonrpc: jsonrpc.to_owned(),
            id: object.get("id").cloned(),
            method: method.to_owned(),
            params: object.get("params").cloned(),
        })
    }
}
