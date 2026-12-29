use super::json_value::JsonValue;

pub fn json_value_from_serde_total(value: serde_json::Value) -> JsonValue {
    match value {
        serde_json::Value::Null => JsonValue::Null,
        serde_json::Value::Bool(b) => JsonValue::Bool(b),
        serde_json::Value::Number(n) => match (n.as_i64(), n.as_f64()) {
            (Some(i), _) => JsonValue::Integer(i),
            (None, Some(d)) => JsonValue::Double(d),
            (None, None) => JsonValue::Null,
        },
        serde_json::Value::String(s) => JsonValue::String(s),
        serde_json::Value::Array(a) => JsonValue::Array(a.into_iter().map(json_value_from_serde_total).collect()),
        serde_json::Value::Object(m) => {
            JsonValue::Object(m.into_iter().map(|(k, v)| (k, json_value_from_serde_total(v))).collect())
        }
    }
}
