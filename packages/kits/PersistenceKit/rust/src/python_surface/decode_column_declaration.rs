use super::decode_column_type::decode_column_type;
use super::decode_typed_value::decode_typed_value;
use super::json_fields::JsonFields;
use crate::{ColumnDeclaration, ColumnRole, StorageResult};
use serde_json::Value;

pub(crate) fn decode_column_declaration(value: &Value, path: &str) -> StorageResult<ColumnDeclaration> {
    let fields = JsonFields::object(value, path)?;
    fields.only(&["name", "type", "nullable", "default", "role"])?;
    Ok(ColumnDeclaration {
        name: fields.string("name")?,
        column_type: decode_column_type(fields.required("type")?, &fields.key_path("type"))?,
        nullable: fields.flag("nullable")?,
        default_value: fields
            .optional("default")
            .map(|default| decode_typed_value(default, &fields.key_path("default")))
            .transpose()?,
        role: fields.optional_string("role")?.map(|role| decode_role(&role, &fields.key_path("role"))).transpose()?,
    })
}

fn decode_role(role: &str, path: &str) -> StorageResult<ColumnRole> {
    match role {
        "created_hlc" => Ok(ColumnRole::CreatedHlc),
        "tombstoned_hlc" => Ok(ColumnRole::TombstonedHlc),
        other => Err(JsonFields::refuse(path, &format!("unknown column role {other:?}"))),
    }
}
