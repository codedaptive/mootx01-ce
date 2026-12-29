//! `parse_csv`: a CSV file to a schema and typed rows, with its line splitter.

use std::collections::{BTreeMap, HashMap};

use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::types::{ColumnType, TypedValue};
use persistence_kit::validate_sql_identifier;

use super::column_spec::ColumnSpec;
use super::infer_column_type::infer_column_type;
use super::parse_csv_record::parse_csv_record;
use super::parse_result::ParseResult;
use super::parse_typed_value::parse_typed_value;

/// Parse a CSV file into a DatasetSchema and typed rows.
///
/// Header row required (first line). Type inference per column: try Int64,
/// then f64, else TEXT. Empty cells → null. One transaction per call.
///
/// RFC-4180 CSV handling:
///   - Fields may be quoted (double-quote wrapper, double-double-quote escape).
///   - Bare (unquoted) fields are trimmed of leading/trailing whitespace.
///   - CRLF and LF line endings are both accepted.
///   - Empty string in an unquoted cell → TypedValue::Null.
///
/// When `column_hints` is non-empty and the hint carries a type, the declared
/// type overrides inference for that column.
pub(super) fn parse_csv(path: &str, column_hints: &[ColumnSpec]) -> Result<ParseResult, String> {
    let data = std::fs::read(path).map_err(|e| {
        format!("moot_file_dataset: cannot read csv_path: {} ({})", path, e)
    })?;
    let content = String::from_utf8(data).map_err(|_| {
        "moot_file_dataset: csv_path is not valid UTF-8".to_string()
    })?;

    let csv_lines = split_csv_lines(&content);
    if csv_lines.is_empty() {
        return Err("moot_file_dataset: csv_path is empty (header row required)".to_string());
    }

    // Parse header row to get column names.
    let headers = parse_csv_record(&csv_lines[0]);
    if headers.is_empty() {
        return Err("moot_file_dataset: CSV header row is empty".to_string());
    }

    // Validate all header-derived column names.
    for h in &headers {
        validate_sql_identifier(h).map_err(|_| {
            format!(
                "moot_file_dataset: CSV header \"{}\" is not a valid column identifier. \
                Column names must match [A-Za-z_][A-Za-z0-9_]*.",
                h
            )
        })?;
    }

    // Build hint lookup for type overrides (column-name → ColumnType).
    let hint_map: HashMap<&str, ColumnType> = column_hints
        .iter()
        .filter_map(|spec| spec.column_type.map(|t| (spec.name.as_str(), t)))
        .collect();

    // Accumulate raw cell values per column for type inference.
    let data_lines = &csv_lines[1..];
    let mut raw_rows_by_col: HashMap<&str, Vec<Option<String>>> = HashMap::new();
    for h in &headers {
        raw_rows_by_col.insert(h.as_str(), Vec::new());
    }

    for line in data_lines {
        let fields = parse_csv_record(line);
        for (i, h) in headers.iter().enumerate() {
            // Empty string → None (converts to TypedValue::Null during build phase).
            let val: Option<String> = if i < fields.len() && !fields[i].is_empty() {
                Some(fields[i].clone())
            } else {
                None
            };
            raw_rows_by_col.get_mut(h.as_str()).unwrap().push(val);
        }
    }

    // Infer column types from values, or use the caller-supplied hint.
    let mut column_decls: Vec<ColumnDeclaration> = Vec::new();
    let mut column_types: HashMap<String, ColumnType> = HashMap::new();
    for h in &headers {
        let col_type = if let Some(&ht) = hint_map.get(h.as_str()) {
            ht
        } else {
            let non_nil_values: Vec<&str> = raw_rows_by_col[h.as_str()]
                .iter()
                .filter_map(|v| v.as_deref())
                .collect();
            infer_column_type(&non_nil_values)
        };
        column_decls.push(ColumnDeclaration::new(h.clone(), col_type));
        column_types.insert(h.clone(), col_type);
    }

    let schema = DatasetSchema {
        columns: column_decls,
        primary_key_column: None,
    };

    // Build typed rows.
    let row_count = raw_rows_by_col.values().next().map(|v| v.len()).unwrap_or(0);
    let mut typed_rows: Vec<BTreeMap<String, TypedValue>> = Vec::with_capacity(row_count);
    for i in 0..row_count {
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        for h in &headers {
            let raw = raw_rows_by_col[h.as_str()].get(i).and_then(|v| v.as_deref());
            let col_type = column_types.get(h).copied().unwrap_or(ColumnType::Text);
            row.insert(h.clone(), parse_typed_value(raw, col_type));
        }
        typed_rows.push(row);
    }

    Ok(ParseResult { schema, rows: typed_rows })
}

/// Split CSV content into non-empty logical lines (normalising CRLF and CR).
fn split_csv_lines(content: &str) -> Vec<String> {
    let normalized = content
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    normalized
        .split('\n')
        .filter(|line| !line.trim().is_empty())
        .map(|s| s.to_string())
        .collect()
}
