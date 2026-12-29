use super::JsonValue;

pub fn proxy_is_jsonrpc_response(body: &[u8]) -> bool {
    let Ok(JsonValue::Object(members)) = JsonValue::parse(body) else {
        return false;
    };
    matches!(members.get("jsonrpc"), Some(JsonValue::String(version)) if version == "2.0")
        && members.contains_key("id")
        && (members.contains_key("result") != members.contains_key("error"))
}
