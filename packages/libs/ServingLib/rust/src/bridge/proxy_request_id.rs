use crate::frames::{wire_json_to_string, JsonValue};

use super::proxy_id_number_token::proxy_id_number_token;
use super::proxy_raw_id_literal::proxy_raw_id_literal;

const NULL_ID: &str = "null";

pub fn proxy_request_id(frame: &[u8]) -> Option<String> {
    let Ok(JsonValue::Object(members)) = JsonValue::parse(frame) else {
        return Some(NULL_ID.to_owned());
    };
    Some(match members.get("id")? {
        JsonValue::String(id) => wire_json_to_string(&serde_json::Value::String(id.clone())),
        JsonValue::Integer(_) | JsonValue::Double(_) => {
            proxy_raw_id_literal(frame).map(proxy_id_number_token).unwrap_or_else(|| NULL_ID.to_owned())
        }
        _ => NULL_ID.to_owned(),
    })
}
