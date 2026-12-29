use super::json_fields::JsonFields;
use crate::{IndexCollation, IndexDeclaration, StorageResult};
use serde_json::Value;

pub(crate) fn decode_index_declaration(value: &Value, path: &str) -> StorageResult<IndexDeclaration> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&["name", "table", "columns", "unique", "collation"])?;
    Ok(IndexDeclaration {
        name: fields.string("name")?,
        table: fields.string("table")?,
        columns: fields.strings("columns")?,
        unique: fields.flag("unique")?,
        predicate: None,
        collation: fields
            .optional_string("collation")?
            .map(|collation| match collation.as_str() {
                "byte_order" => Ok(IndexCollation::ByteOrder),
                other => Err(JsonFields::refuse(&fields.key_path("collation"), &format!("unknown collation {other:?}"))),
            })
            .transpose()?,
    })
}
