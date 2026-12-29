use super::json_value_from_serde_total::json_value_from_serde_total;
use super::jsonrpc_error::JSONRPCError;
use super::to_sj::to_sj;
use super::wire_json_to_string::wire_json_to_string;

impl JSONRPCError {
    pub(crate) fn encoded_text(&self) -> String {
        let message = wire_json_to_string(&serde_json::Value::String(self.message.clone()));
        let data = match &self.data {
            Some(data) => format!(",\"data\":{}", wire_json_to_string(&to_sj(json_value_from_serde_total(data.clone())))),
            None => String::new(),
        };
        format!("{{\"code\":{},\"message\":{message}{data}}}", self.code)
    }
}
