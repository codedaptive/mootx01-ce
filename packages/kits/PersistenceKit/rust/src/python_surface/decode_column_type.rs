use super::json_fields::JsonFields;
use crate::{ColumnType, StorageResult};
use serde_json::Value;

pub(crate) fn decode_column_type(value: &Value, path: &str) -> StorageResult<ColumnType> {
    match JsonFields::string_of(value, path)?.as_str() {
        "uuid" => Ok(ColumnType::Uuid),
        "bitmap" => Ok(ColumnType::Bitmap),
        "text" => Ok(ColumnType::Text),
        "timestamp" => Ok(ColumnType::Timestamp),
        "float" => Ok(ColumnType::Float),
        "int" => Ok(ColumnType::Int),
        "bool" => Ok(ColumnType::Bool),
        "blob" => Ok(ColumnType::Blob),
        "json" => Ok(ColumnType::Json),
        "hlc" => Ok(ColumnType::Hlc),
        "fingerprint" => Ok(ColumnType::Fingerprint),
        other => Err(JsonFields::refuse(path, &format!("unknown column type {other:?}"))),
    }
}
