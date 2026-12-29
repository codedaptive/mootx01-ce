use super::decode_column_declaration::decode_column_declaration;
use super::decode_generated_column::decode_generated_column;
use super::json_fields::JsonFields;
use crate::{StorageResult, TableDeclaration};
use serde_json::Value;

pub(crate) fn decode_table_declaration(value: &Value, path: &str) -> StorageResult<TableDeclaration> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&[
        "name",
        "columns",
        "primary_key",
        "unique_constraints",
        "generated_columns",
        "append_only",
        "hashable",
    ])?;
    Ok(TableDeclaration {
        name: fields.string("name")?,
        columns: fields.list("columns", decode_column_declaration)?,
        primary_key: fields.strings("primary_key")?,
        unique_constraints: fields.optional_list("unique_constraints", JsonFields::strings_of)?,
        generated_columns: fields.optional_list("generated_columns", decode_generated_column)?,
        append_only: fields.flag("append_only")?,
        hashable: fields.flag("hashable")?,
    })
}
