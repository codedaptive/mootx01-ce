//! `pg_bind_value`: the value a RowStore write binds, and the declared column type checks.

use super::*;

/// The value a RowStore write binds for `column` of `table`.
///
/// On a RowEncryption estate a protected column's sealed envelope is a `Blob`,
/// but PostgreSQL stores protected columns as TEXT and postgres-types refuses
/// to bind `Vec<u8>` into TEXT. Such a blob binds as `"\x"` followed by the
/// lowercase hex of its bytes; lowercase hex sorts in byte order under
/// `COLLATE "C"`, so B-4's ORDER BY still orders the stored bytes, and
/// `decrypted_for_read` opens that form on read. The schema can be `None`
/// before open; every protected column is TEXT, so only a column the schema
/// declares with another type keeps its blob. Every other value binds unchanged.
pub(super) fn pg_bind_value(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    column: &str,
    value: &TypedValue,
    config: &EstateEncryptionConfig,
) -> TypedValue {
    match value {
        TypedValue::Blob(bytes)
            if config.uses_row_crypto()
                && protected_cols_for_table(table).contains(&column)
                && !declared_non_text_column(schema, table, column) =>
        {
            TypedValue::Text(bytes.iter().fold(String::from("\\x"), |mut hex, byte| {
                hex.push_str(&format!("{byte:02x}"));
                hex
            }))
        }
        _ => value.clone(),
    }
}

/// True when `schema` declares `column` of `table`, regular or generated, with
/// a type other than TEXT.
fn declared_non_text_column(schema: Option<&SchemaDeclaration>, table: &str, column: &str) -> bool {
    schema
        .and_then(|s| s.tables.iter().find(|t| t.name == table))
        .is_some_and(|t| {
            t.columns
                .iter()
                .map(|column| (&column.name, column.column_type))
                .chain(t.generated_columns.iter().map(|column| (&column.name, column.column_type)))
                .any(|(name, column_type)| name == column && column_type != ColumnType::Text)
        })
}

pub(super) fn declared_text_column(schema: Option<&SchemaDeclaration>, table: &str, column: &str) -> bool {
    schema
        .and_then(|s| s.tables.iter().find(|t| t.name == table))
        .is_some_and(|t| {
            t.columns
                .iter()
                .map(|column| (&column.name, column.column_type))
                .chain(t.generated_columns.iter().map(|column| (&column.name, column.column_type)))
                .any(|(name, column_type)| name == column && column_type == ColumnType::Text)
        })
}
