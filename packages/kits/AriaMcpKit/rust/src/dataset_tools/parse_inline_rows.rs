//! `parse_inline_rows`: inline JSON rows to a schema and typed rows.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::types::{ColumnType, TypedValue};

use super::column_spec::ColumnSpec;
use super::json_value_to_typed;
use super::parse_result::ParseResult;

/// Parse inline rows from a JsonValue array into a DatasetSchema and typed rows.
///
/// Each array element must be a JSON object. Column schema is derived from the
/// provided column_specs (all names already validated by the caller).
pub(super) fn parse_inline_rows(
    value: &JsonValue,
    column_specs: &[ColumnSpec],
) -> Result<ParseResult, String> {
    let arr = match value {
        JsonValue::Array(a) => a,
        _ => return Err("moot_file_dataset: rows must be a JSON array".to_string()),
    };

    // Build column declarations from provided specs (names already validated).
    let column_decls: Vec<ColumnDeclaration> = column_specs
        .iter()
        .map(|spec| ColumnDeclaration::new(spec.name.clone(), spec.column_type.unwrap_or(ColumnType::Text)))
        .collect();
    let schema = DatasetSchema {
        columns: column_decls,
        primary_key_column: None,
    };

    let mut typed_rows: Vec<BTreeMap<String, TypedValue>> = Vec::with_capacity(arr.len());
    for element in arr {
        let obj = match element {
            JsonValue::Object(o) => o,
            _ => return Err("moot_file_dataset: each row must be a JSON object".to_string()),
        };
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        for spec in column_specs {
            let tv = obj
                .get(&spec.name)
                .map(|jv| json_value_to_typed(jv, spec.column_type))
                .unwrap_or(TypedValue::Null);
            row.insert(spec.name.clone(), tv);
        }
        // Keys not in the column spec are silently dropped (no unknown-column path).
        typed_rows.push(row);
    }

    Ok(ParseResult { schema, rows: typed_rows })
}
