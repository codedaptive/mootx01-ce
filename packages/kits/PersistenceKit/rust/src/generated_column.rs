//! Generated (computed) columns and the structured expression
//! algebra that defines them: `GeneratedColumn` and `GeneratedExpression`.
//!
//! A structured expression has exactly one meaning that every
//! backend realizes faithfully: SQLite and PostgreSQL render it to
//! identical bit-operator DDL inside GENERATED ALWAYS AS (...)
//! STORED; the InMemory backend evaluates it directly against the
//! row at write time. One expression, three faithful realizations,
//! no SQL-text escape hatch. All three backends ship in the Rust
//! version: InMemory evaluates directly, and the SQLite and
//! PostgreSQL backends render the expression via render_sql.

mod generated_expression;
mod integer_value;

pub use generated_expression::GeneratedExpression;
pub use integer_value::integer_value;

use crate::types::ColumnType;

/// A column whose value is computed from an expression over other
/// columns in the same row. Always STORED: PostgreSQL has no
/// VIRTUAL generated columns, so STORED is the only representation
/// both SQL backends honor identically. The InMemory backend
/// materializes the value on every row write.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedColumn {
    pub name: String,
    /// Result type. Typically Int, Bitmap, or Bool. Drives the SQL
    /// column type and the InMemory stored TypedValue variant.
    pub column_type: ColumnType,
    pub expression: GeneratedExpression,
}

impl GeneratedColumn {
    pub fn new(
        name: impl Into<String>,
        column_type: ColumnType,
        expression: GeneratedExpression,
    ) -> Self {
        GeneratedColumn {
            name: name.into(),
            column_type,
            expression,
        }
    }
}
