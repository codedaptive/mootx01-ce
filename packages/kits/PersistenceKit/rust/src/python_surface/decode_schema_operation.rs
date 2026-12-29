use super::decode_column_declaration::decode_column_declaration;
use super::decode_index_declaration::decode_index_declaration;
use super::decode_table_declaration::decode_table_declaration;
use super::json_fields::JsonFields;
use crate::{SchemaOperation, StorageResult};
use serde_json::Value;

pub(crate) fn decode_schema_operation(value: &Value, path: &str) -> StorageResult<SchemaOperation> {
    let fields = JsonFields::object(value, path)?;
    let op = fields.string("op")?;
    match op.as_str() {
        "create_table" => {
            fields.only(&["op", "table"])?;
            decode_table_declaration(fields.required("table")?, &fields.key_path("table")).map(SchemaOperation::CreateTable)
        }
        "drop_table" => {
            fields.only(&["op", "name"])?;
            Ok(SchemaOperation::DropTable { name: fields.string("name")? })
        }
        "add_column" => {
            fields.only(&["op", "table", "column"])?;
            Ok(SchemaOperation::AddColumn {
                table: fields.string("table")?,
                column: decode_column_declaration(fields.required("column")?, &fields.key_path("column"))?,
            })
        }
        "drop_column" => {
            fields.only(&["op", "table", "column_name"])?;
            Ok(SchemaOperation::DropColumn { table: fields.string("table")?, column_name: fields.string("column_name")? })
        }
        "rename_column" => {
            fields.only(&["op", "table", "from", "to"])?;
            Ok(SchemaOperation::RenameColumn {
                table: fields.string("table")?,
                from: fields.string("from")?,
                to: fields.string("to")?,
            })
        }
        "add_index" => {
            fields.only(&["op", "index"])?;
            decode_index_declaration(fields.required("index")?, &fields.key_path("index")).map(SchemaOperation::AddIndex)
        }
        "drop_index" => {
            fields.only(&["op", "name"])?;
            Ok(SchemaOperation::DropIndex { name: fields.string("name")? })
        }
        "custom" => {
            fields.only(&["op", "sqlite", "postgresql"])?;
            Ok(SchemaOperation::Custom {
                sqlite: fields.optional_string("sqlite")?,
                postgresql: fields.optional_string("postgresql")?,
            })
        }
        "rebuild_table" => {
            fields.only(&["op", "name"])?;
            Ok(SchemaOperation::RebuildTable { name: fields.string("name")? })
        }
        other => Err(JsonFields::refuse(&fields.key_path("op"), &format!("unknown operation {other:?}"))),
    }
}
