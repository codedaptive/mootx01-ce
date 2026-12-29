//! `DatasetSchema`: a dataset table's columns and optional primary key.

use crate::schema::ColumnDeclaration;

/// Column declarations and optional primary-key for a dataset table.
///
/// Column names are user-supplied and pass `validate_sql_identifier`
/// before any DDL is emitted.
#[derive(Debug, Clone)]
pub struct DatasetSchema {
    /// Declared columns. Each `name` is validated before DDL is built.
    pub columns: Vec<ColumnDeclaration>,

    /// Optional primary-key column name.
    ///
    /// When `Some`, the named column carries a PRIMARY KEY constraint in the
    /// CREATE TABLE DDL, and `append_rows` pre-sorts rows ascending by that
    /// column before insertion so rowid assignment tracks key order.
    ///
    /// When `None` the backend uses its synthetic key (SQLite rowid).
    pub primary_key_column: Option<String>,
}
