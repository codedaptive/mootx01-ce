//! materialize_generated: compute a table's generated columns into a row.

use crate::generated_column::GeneratedColumn;
use crate::types::TypedValue;
use std::collections::BTreeMap;

// ----- Generated column materialization -----

/// Materialize a table's generated columns into a row map. Each
/// expression is evaluated against the row's other values and the
/// integer result is wrapped in the column's declared TypedValue
/// variant. Mirrors what SQLite and PostgreSQL compute in their
/// STORED generated columns, so a query against any backend returns
/// the same materialized value.
pub(super) fn materialize_generated(generated: &[GeneratedColumn], row: &mut BTreeMap<String, TypedValue>) {
    for gen in generated {
        let raw = gen.expression.evaluate(row);
        let value = match gen.column_type {
            crate::types::ColumnType::Bitmap => TypedValue::Bitmap(raw),
            crate::types::ColumnType::Bool => TypedValue::Bool(raw != 0),
            _ => TypedValue::Int(raw),
        };
        row.insert(gen.name.clone(), value);
    }
}
