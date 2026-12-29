use std::collections::BTreeMap;
use std::sync::Mutex;

use serving_lib::{JSONRPCError, JSONRPCHandler, JSONRPCRequest, JSONRPCResponse, JsonValue, ResponsePayload};

pub(crate) const PARSE_PREFIX: &str = "Parse error: ";

#[derive(Default)]
pub(crate) struct RecordingHandler {
    pub(crate) received: Mutex<Vec<JSONRPCRequest>>,
}

impl JSONRPCHandler for RecordingHandler {
    fn handle(&self, request: &JSONRPCRequest) -> Option<JSONRPCResponse> {
        self.received.lock().unwrap().push(request.clone());
        let id = request.id.clone()?;
        let result = BTreeMap::from([("method".to_owned(), JsonValue::String(request.method.clone()))]);
        Some(JSONRPCResponse::ok(id, JsonValue::Object(result)))
    }
}

pub(crate) fn failure(code: i64, message: &str) -> Option<JSONRPCResponse> {
    Some(JSONRPCResponse::failure(JsonValue::Null, JSONRPCError { code, message: message.to_owned(), data: None }))
}

pub(crate) fn parse_prefix_only(response: Option<JSONRPCResponse>) -> Option<JSONRPCResponse> {
    response.map(|mut response| {
        if let ResponsePayload::Error(error) = &mut response.payload {
            if error.message.starts_with(PARSE_PREFIX) {
                error.message = PARSE_PREFIX.to_owned();
            }
        }
        response
    })
}

pub fn jv(value: serde_json::Value) -> JsonValue {
    JsonValue::try_from(value).unwrap()
}

pub fn nested(open: &str, close: &str, count: usize) -> String {
    format!("{}{}", open.repeat(count), close.repeat(count))
}

pub fn nested_arrays(levels: usize) -> serde_json::Value {
    (1..levels).fold(serde_json::json!([]), |inner, _| serde_json::json!([inner]))
}

pub fn nested_value(levels: usize) -> JsonValue {
    (1..levels).fold(JsonValue::Array(Vec::new()), |inner, _| JsonValue::Array(vec![inner]))
}

pub fn nested_objects(levels: usize) -> serde_json::Value {
    (1..levels).fold(serde_json::json!({}), |inner, _| serde_json::json!({ "k": inner }))
}

pub fn nested_object_value(levels: usize) -> JsonValue {
    (1..levels).fold(JsonValue::Object(BTreeMap::new()), |inner, _| {
        JsonValue::Object(BTreeMap::from([("k".into(), inner)]))
    })
}

pub fn float_parse_rows() -> Vec<(String, u64)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/json_float_parse_v1.json");
    let vector: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(vector["format"], "json-float-parse-v1");
    vector["rows"].as_array().unwrap().iter().map(|row| {
        (row["literal"].as_str().unwrap().to_owned(), u64::from_str_radix(row["bits"].as_str().unwrap(), 16).unwrap())
    }).collect()
}

pub fn number_token_rows() -> Vec<(String, String)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/mcp_number_tokens_v1.json");
    let vector: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(vector["format"], "mcp-number-tokens-v1");
    vector["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["literal"].as_str().unwrap().to_owned(), row["wire"].as_str().unwrap().to_owned()))
        .collect()
}
