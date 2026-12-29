use super::jsonrpc_response::JSONRPCResponse;
use super::response_payload::ResponsePayload;
use super::to_sj::to_sj;
use super::wire_json_to_string::wire_json_to_string;

impl JSONRPCResponse {
    pub fn encoded(&self) -> Vec<u8> {
        let id = wire_json_to_string(&to_sj(self.id.clone()));
        let payload = match &self.payload {
            ResponsePayload::Result(result) => format!("\"result\":{}", wire_json_to_string(&to_sj(result.clone()))),
            ResponsePayload::Error(error) => format!("\"error\":{}", error.encoded_text()),
        };
        format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},{payload}}}").into_bytes()
    }
}
