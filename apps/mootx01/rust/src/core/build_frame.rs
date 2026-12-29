use serving_lib::{json_value_from_serde_total, JSONRPCRequest, JsonValue};

pub(crate) fn build_frame(id: i64, method: &str, params: &serde_json::Value) -> String {
    let request = JSONRPCRequest {
        jsonrpc: "2.0".to_string(),
        id: Some(JsonValue::Integer(id)),
        method: method.to_string(),
        params: Some(json_value_from_serde_total(params.clone())),
    };
    String::from_utf8_lossy(&request.encoded()).into_owned()
}

#[cfg(test)]
#[path = "build_frame_tests.rs"]
mod tests;
