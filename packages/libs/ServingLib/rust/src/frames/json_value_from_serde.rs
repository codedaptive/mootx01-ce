use super::json_value::JsonValue;
use super::json_value_error::JSONValueError;

impl TryFrom<serde_json::Value> for JsonValue {
    type Error = JSONValueError;

    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        converted(value, 0)
    }
}

fn converted(value: serde_json::Value, depth: usize) -> Result<JsonValue, JSONValueError> {
    Ok(match value {
        serde_json::Value::Null => JsonValue::Null,
        serde_json::Value::Bool(b) => JsonValue::Bool(b),
        serde_json::Value::Number(n) => number(&n)?,
        serde_json::Value::String(s) => JsonValue::String(s),
        serde_json::Value::Array(a) => {
            let level = entered(depth)?;
            JsonValue::Array(a.into_iter().map(|e| converted(e, level)).collect::<Result<_, _>>()?)
        }
        serde_json::Value::Object(m) => {
            let level = entered(depth)?;
            JsonValue::Object(m.into_iter().map(|(k, v)| Ok((k, converted(v, level)?))).collect::<Result<_, _>>()?)
        }
    })
}

fn number(n: &serde_json::Number) -> Result<JsonValue, JSONValueError> {
    if let Some(i) = n.as_i64() {
        return Ok(JsonValue::Integer(i));
    }
    match n.as_f64() {
        Some(d) if d.is_finite() => Ok(JsonValue::Double(d)),
        _ => Err(JSONValueError::UnsupportedType("non-finite number".to_owned())),
    }
}

fn entered(depth: usize) -> Result<usize, JSONValueError> {
    let level = depth + 1;
    if level > JsonValue::DEEPEST_ACCEPTED_NESTING {
        return Err(JSONValueError::NestingTooDeep { deepest_accepted: JsonValue::DEEPEST_ACCEPTED_NESTING });
    }
    Ok(level)
}
