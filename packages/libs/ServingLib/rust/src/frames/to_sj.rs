use super::json_value::JsonValue;

pub fn to_sj(v: JsonValue) -> serde_json::Value {
    match v {
        JsonValue::Null => serde_json::Value::Null,
        JsonValue::Bool(b) => serde_json::Value::Bool(b),
        JsonValue::Integer(i) => serde_json::Value::Number(i.into()),
        JsonValue::Double(d) => {
            serde_json::Number::from_f64(d).map(serde_json::Value::Number).unwrap_or(serde_json::Value::Null)
        }
        JsonValue::String(s) => serde_json::Value::String(s),
        JsonValue::Array(a) => serde_json::Value::Array(a.into_iter().map(to_sj).collect()),
        JsonValue::Object(m) => serde_json::Value::Object(m.into_iter().map(|(k, v)| (k, to_sj(v))).collect()),
    }
}
