//! `parse_column_specs`: the `columns` argument to column specs.

use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

use persistence_kit::types::ColumnType;

use super::column_spec::ColumnSpec;

/// Parse the `columns` argument to a list of ColumnSpec.
pub(super) fn parse_column_specs(value: Option<&JsonValue>) -> Result<Vec<ColumnSpec>, JSONRPCError> {
    let arr = match value {
        None => return Ok(vec![]),
        Some(JsonValue::Array(a)) => a,
        _ => {
            return Err(JSONRPCError::new(
                JSONRPCErrorCode::INVALID_PARAMS,
                "moot_file_dataset: columns must be an array",
            ))
        }
    };

    let mut specs = Vec::with_capacity(arr.len());
    for element in arr {
        let obj = match element {
            JsonValue::Object(o) => o,
            _ => {
                return Err(JSONRPCError::new(
                    JSONRPCErrorCode::INVALID_PARAMS,
                    "moot_file_dataset: each column must be an object with 'name'",
                ))
            }
        };
        let name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                JSONRPCError::new(
                    JSONRPCErrorCode::INVALID_PARAMS,
                    "moot_file_dataset: each column must be an object with 'name'",
                )
            })?
            .to_string();

        let column_type: Option<ColumnType> = if let Some(type_str) = obj.get("type").and_then(|v| v.as_str()) {
            let ct = match type_str.to_lowercase().as_str() {
                "text" | "string" => ColumnType::Text,
                "int" | "integer" => ColumnType::Int,
                "float" | "real" | "double" => ColumnType::Float,
                "bool" | "boolean" => ColumnType::Bool,
                other => {
                    return Err(JSONRPCError::new(
                        JSONRPCErrorCode::INVALID_PARAMS,
                        format!(
                            "moot_file_dataset: unknown column type '{}'. Supported: text, int, float, bool",
                            other
                        ),
                    ))
                }
            };
            Some(ct)
        } else {
            None // Will be inferred from values.
        };

        specs.push(ColumnSpec { name, column_type });
    }
    Ok(specs)
}
