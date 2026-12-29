use super::hex_blob::HexBlob;
use super::json_fields::JsonFields;
use crate::sqlite::BoundStatement;
use crate::StorageResult;
use rusqlite::types::Value as SqlValue;
use serde_json::Value;

pub(crate) fn decode_bound_statement(value: &Value, path: &str) -> StorageResult<BoundStatement> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&["sql", "params"])?;
    Ok(BoundStatement { sql: fields.string("sql")?, params: fields.optional_list("params", decode_param)? })
}

fn decode_param(value: &Value, path: &str) -> StorageResult<SqlValue> {
    match value {
        Value::Null => Ok(SqlValue::Null),
        Value::String(text) => Ok(SqlValue::Text(text.clone())),
        Value::Object(_) => {
            let fields = JsonFields::object(value, path)?;
            fields.only(&["blob"])?;
            HexBlob::decode(&fields.string("blob")?, &fields.key_path("blob")).map(SqlValue::Blob)
        }
        Value::Array(_) => Err(JsonFields::refuse(path, "expected null, a number, a string or a blob object")),
        Value::Bool(_) | Value::Number(_) => {
            let number = JsonFields::number(value, path)?;
            match (number.as_i64(), number.is_f64()) {
                (Some(integer), _) => Ok(SqlValue::Integer(integer)),
                (None, true) => number.as_f64().map(SqlValue::Real).ok_or_else(|| JsonFields::refuse(path, "expected a number")),
                (None, false) => Err(JsonFields::refuse(path, "integer outside i64 range")),
            }
        }
    }
}
