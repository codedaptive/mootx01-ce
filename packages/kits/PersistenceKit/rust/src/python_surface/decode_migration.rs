use super::decode_schema_operation::decode_schema_operation;
use super::json_fields::JsonFields;
use crate::{Migration, StorageResult};
use serde_json::Value;

pub(crate) fn decode_migration(value: &Value, path: &str) -> StorageResult<Migration> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&["from_version", "to_version", "operations"])?;
    Ok(Migration {
        from_version: fields.version("from_version")?,
        to_version: fields.version("to_version")?,
        operations: fields.list("operations", decode_schema_operation)?,
    })
}
