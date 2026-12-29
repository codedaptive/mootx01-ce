use super::decode_index_declaration::decode_index_declaration;
use super::decode_migration::decode_migration;
use super::decode_table_declaration::decode_table_declaration;
use super::json_fields::JsonFields;
use crate::{SchemaDeclaration, StorageResult};
use serde_json::Value;

pub(crate) fn decode_schema_declaration(value: &Value, path: &str) -> StorageResult<SchemaDeclaration> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&["kit_id", "version", "tables", "indices", "migrations"])?;
    Ok(SchemaDeclaration {
        kit_id: fields.string("kit_id")?,
        version: fields.version("version")?,
        tables: fields.optional_list("tables", decode_table_declaration)?,
        indices: fields.optional_list("indices", decode_index_declaration)?,
        migrations: fields.optional_list("migrations", decode_migration)?,
    })
}
