use serde_json::Value;

pub fn resident_output_object_refusal(text: &str) -> Option<String> {
    let reason = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(_)) => return None,
        Ok(Value::Array(_)) => "top-level array".into(),
        Ok(Value::String(_)) => "top-level string".into(),
        Ok(Value::Number(_)) => "top-level number".into(),
        Ok(Value::Bool(_)) => "top-level boolean".into(),
        Ok(Value::Null) => "top-level null".into(),
        Err(error) => format!("invalid JSON at line {} column {}", error.line(), error.column()),
    };
    Some(format!("output is not a JSON object: {} scalars, {reason}", text.chars().count()))
}
