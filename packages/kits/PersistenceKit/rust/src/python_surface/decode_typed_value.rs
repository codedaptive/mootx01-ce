use super::hex_blob::HexBlob;
use super::json_fields::JsonFields;
use crate::timestamp::parse_iso8601;
use crate::{StorageResult, TypedValue};
use serde_json::Value;

pub(crate) fn decode_typed_value(value: &Value, path: &str) -> StorageResult<TypedValue> {
    if value.is_null() {
        return Ok(TypedValue::Null);
    }
    let fields = JsonFields::object(value, path)?;
    let kind = fields.sole_key()?;
    let at = fields.key_path(kind);
    let inner = fields.required(kind)?;
    match kind {
        "int" => JsonFields::integer_of(inner, &at).map(TypedValue::Int),
        "bitmap" => JsonFields::integer_of(inner, &at).map(TypedValue::Bitmap),
        "bool" => JsonFields::flag_of(inner, &at).map(TypedValue::Bool),
        "float" => JsonFields::number(inner, &at)?
            .as_f64()
            .map(TypedValue::Float)
            .ok_or_else(|| JsonFields::refuse(&at, "expected a number")),
        "text" => JsonFields::string_of(inner, &at).map(TypedValue::Text),
        "blob" => HexBlob::decode(&JsonFields::string_of(inner, &at)?, &at).map(TypedValue::Blob),
        "uuid" => uuid::Uuid::parse_str(&JsonFields::string_of(inner, &at)?)
            .map(TypedValue::Uuid)
            .map_err(|_| JsonFields::refuse(&at, "not a UUID")),
        "timestamp" => parse_iso8601(&JsonFields::string_of(inner, &at)?)
            .map(TypedValue::Timestamp)
            .ok_or_else(|| JsonFields::refuse(&at, "not an ISO 8601 timestamp")),
        "json" => JsonFields::string_of(inner, &at).map(|text| TypedValue::Json(text.into_bytes())),
        other => Err(JsonFields::refuse(path, &format!("unsupported default kind {other:?}"))),
    }
}
