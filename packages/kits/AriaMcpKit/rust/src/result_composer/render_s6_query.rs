//! `render_s6_query`: the S6 dataset query surface.

use super::{s6_encode_cell, ComposedResult, TabularCellValue, TabularQueryData, SEP};
use serde_json::{json, Value};

/// Render the S6 dataset query surface. Values are display text, not an exact
/// round-trip (see `s6_quote_if_needed`). The §11.1 `·`→`-` replacement NEVER applies.
pub fn render_s6_query(data: &TabularQueryData) -> ComposedResult {
    let total_part = data.total
        .map(|t| format!(" of {}", t))
        .unwrap_or_default();
    let header = format!(
        "dataset {} \"{}\": returned{} matching rows (limit {}, ordered by {} {})",
        data.dataset_id, data.dataset_name,
        format!(" {}{}", data.returned, total_part),
        data.limit, data.order_column, data.order_direction
    );
    let col_header = data.columns.join(SEP);
    let mut lines = vec![header, col_header];
    for row_vals in &data.rows {
        let fields: Vec<String> = row_vals.iter().map(|v| {
            match v {
                None => String::new(),   // NULL = empty unquoted
                Some(val) => s6_encode_cell(val),
            }
        }).collect();
        lines.push(fields.join(SEP));
    }
    // Structured columns + rows for the capabilities block.
    let structured_cols: Value = Value::Array(data.columns.iter().map(|c| json!(c)).collect());
    let structured_rows: Value = Value::Array(data.rows.iter().map(|row| {
        Value::Array(row.iter().map(|v| {
            match v {
                None => Value::Null,
                Some(TabularCellValue::Text(s)) => json!(s),
                Some(TabularCellValue::Integer(i)) => json!(i),
                Some(TabularCellValue::Float(d)) => json!(d),
                Some(TabularCellValue::Bool(b)) => json!(b),
            }
        }).collect())
    }).collect());
    let structured = json!({"columns": structured_cols, "rows": structured_rows});
    ComposedResult { text: lines.join("\n"), structured: Some(structured) }
}
