//! `select_sql` and `row_where_sql`: SELECT text with its WHERE, ORDER BY, LIMIT and OFFSET.

use super::*;

pub(super) fn row_where_sql(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    predicate: &StoragePredicate,
    binds: &mut Vec<TypedValue>,
) -> StorageResult<String> {
    crate::error::validate_text_predicate_columns(table, Some(predicate), |c| table_column_type(schema, table, c))?;
    compile_predicate(predicate, binds, &|column| declared_text_column(schema, table, column))
}

/// `SELECT <select_list> FROM <table>` with the compiled predicate and its
/// binds, ORDER BY, LIMIT and OFFSET. Declared and generated text ORDER BY
/// columns use `COLLATE "C"` for stored-byte order (ciphertext in Mode 2),
/// whatever the database collation. Plaintext in a UTF8 database matches
/// InMemory I-26 and SQLite BINARY.
/// Only text gets COLLATE: PostgreSQL refuses it on non-collatable types;
/// undeclared columns and tables keep their database ordering. A default-
/// collation index does not serve a `COLLATE "C"` ORDER BY.
pub(super) fn select_sql(
    schema: Option<&SchemaDeclaration>,
    select_list: &str,
    table: &str,
    predicate: Option<&StoragePredicate>,
    order_by: &[OrderClause],
    limit: Option<usize>,
    offset: Option<usize>,
) -> StorageResult<(String, Vec<TypedValue>)> {
    let mut sql = format!("SELECT {select_list} FROM {}", quote_identifier(table));
    let mut binds: Vec<TypedValue> = Vec::new();
    if let Some(p) = predicate {
        // Predicate column names are validated through row_where_sql.
        // Propagate rejection before adding the predicate to the statement.
        sql.push_str(&format!(" WHERE {}", row_where_sql(schema, table, p, &mut binds)?));
    }
    if !order_by.is_empty() {
        // SQL-identifier guard: validate every ORDER BY column name before it is
        // interpolated into the SQL string.
        let parts: Vec<String> = order_by
            .iter()
            .map(|c| {
                validate_sql_identifier(&c.column.name)?;
                let dir = match c.direction {
                    OrderDirection::Ascending => "ASC",
                    OrderDirection::Descending => "DESC",
                };
                let mut term = format!("\"{}\"", c.column.name);
                if declared_text_column(schema, table, &c.column.name) {
                    term.push_str(" COLLATE \"C\"");
                }
                Ok(format!("{term} {dir}"))
            })
            .collect::<StorageResult<_>>()?;
        sql.push_str(&format!(" ORDER BY {}", parts.join(", ")));
    }
    if let Some(l) = limit {
        sql.push_str(&format!(" LIMIT {l}"));
    }
    if let Some(o) = offset {
        if o > 0 {
            sql.push_str(&format!(" OFFSET {o}"));
        }
    }
    Ok((sql, binds))
}
