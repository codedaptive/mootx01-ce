use super::jsonrpc_request::JSONRPCRequest;
use super::to_sj::to_sj;
use super::wire_json_to_string::wire_json_to_string;

impl JSONRPCRequest {
    pub fn encoded(&self) -> Vec<u8> {
        let id = match &self.id {
            Some(id) => format!("\"id\":{},", wire_json_to_string(&to_sj(id.clone()))),
            None => String::new(),
        };
        let method = wire_json_to_string(&serde_json::Value::String(self.method.clone()));
        let params = match &self.params {
            Some(params) => format!(",\"params\":{}", wire_json_to_string(&to_sj(params.clone()))),
            None => String::new(),
        };
        format!("{{\"jsonrpc\":\"2.0\",{id}\"method\":{method}{params}}}").into_bytes()
    }
}
