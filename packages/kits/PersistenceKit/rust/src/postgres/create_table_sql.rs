//! CREATE TABLE, column, default literal, append-only trigger and CREATE INDEX statement text.

use super::*;

/// One column of a CREATE TABLE or ADD COLUMN: name, type, NOT NULL when the
/// column is not nullable, and `DEFAULT <literal>` when it declares a default.
/// Text pinned by the shared fixture `Tests/Conformance/postgres_migration_sql.tsv`;
/// float defaults are the one exception, see `literal_sql`.
pub(super) fn column_sql(col: &crate::schema::ColumnDeclaration) -> String {
    let mut line = format!("{} {}", quote_identifier(&col.name), native_type(col.column_type));
    if !col.nullable {
        line.push_str(" NOT NULL");
    }
    if let Some(default) = &col.default_value {
        line.push_str(" DEFAULT ");
        line.push_str(&literal_sql(default));
    }
    line
}

/// A column default as PostgreSQL literal text: NULL, TRUE/FALSE, integers, floats,
/// and text single-quoted with `'` doubled. Every other value (a UUID, a
/// timestamp, bytes, an HLC, a fingerprint, an array) is NULL there too, so a
/// default of those types is no default at all on PostgreSQL.
/// A float prints through Rust `Display`. The text matches for a finite value
/// whose shortest form has a fraction and no exponent (`0.5`); otherwise only the
/// text differs (`1` for `1.0`, `100000000000000000000` for `1e+20`) and the server
/// stores the same value. NaN and infinity print as bare words, which is not
/// valid SQL, so such a default fails the DDL. No kit declares a float default today.
pub(super) fn literal_sql(v: &TypedValue) -> String {
    match v {
        TypedValue::Null => "NULL".to_string(),
        TypedValue::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        TypedValue::Int(i) | TypedValue::Bitmap(i) => i.to_string(),
        TypedValue::Float(f) => f.to_string(),
        TypedValue::Text(t) => crate::sql_quoting::quote_string_literal(t),
        _ => "NULL".to_string(),
    }
}

pub(super) fn create_table_sql(decl: &TableDeclaration) -> String {
    let mut parts: Vec<String> = decl.columns.iter().map(column_sql).collect();
    for gen in &decl.generated_columns {
        // render_sql emits an integer expression (booleans as 0/1, shared
        // with InMemory/SQLite). A Bool-typed generated column maps to PG
        // BOOLEAN, which won't accept an integer default — cast it.
        let expr = gen.expression.render_sql();
        let expr = if matches!(gen.column_type, ColumnType::Bool) {
            format!("({expr})::boolean")
        } else {
            expr
        };
        parts.push(format!(
            "{} {} GENERATED ALWAYS AS ({}) STORED",
            quote_identifier(&gen.name),
            native_type(gen.column_type),
            expr
        ));
    }
    if !decl.primary_key.is_empty() {
        let cols = decl
            .primary_key
            .iter()
            .map(|c| quote_identifier(c))
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!("PRIMARY KEY ({cols})"));
    }
    for unique in &decl.unique_constraints {
        let cols = unique
            .iter()
            .map(|c| quote_identifier(c))
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!("UNIQUE ({cols})"));
    }
    format!(
        "CREATE TABLE IF NOT EXISTS {} (\n  {}\n)",
        quote_identifier(&decl.name),
        parts.join(",\n  ")
    )
}

pub(super) fn append_only_trigger_statements(decl: &TableDeclaration) -> Vec<String> {
    if !decl.append_only {
        return Vec::new();
    }
    // The derived trigger name is built whole from the table name and then
    // quoted, as the table name is.
    let table = quote_identifier(&decl.name);
    let name = quote_identifier(&format!("trg_{}_append_only", decl.name));
    vec![
        format!("DROP TRIGGER IF EXISTS {name} ON {table}"),
        // Line breaks are kept as written in the statement text.
        format!(
            "CREATE TRIGGER {name}\nBEFORE UPDATE OR DELETE ON {table}\n\
             FOR EACH ROW EXECUTE FUNCTION \"_storagekit_reject_mutation\"()"
        ),
    ]
}

/// `CREATE [UNIQUE] INDEX IF NOT EXISTS`, with a `WHERE` clause for a
/// partial index (`IndexDeclaration::predicate_sql`). With a `ByteOrder`
/// collation, each key column `schema` declares `Text` on `decl.table` is
/// written `COLLATE "C"`; other keys, a table `schema` does not declare and
/// the `WHERE` clause carry no collation.
pub(super) fn create_index_sql(decl: &IndexDeclaration, schema: &SchemaDeclaration) -> Result<String, StorageError> {
    let unique = if decl.unique { "UNIQUE " } else { "" };
    let collated_table = decl
        .collation
        .and_then(|_| schema.tables.iter().find(|t| t.name == decl.table));
    let cols = decl
        .columns
        .iter()
        .map(|c| match collated_table {
            Some(table) if is_text_key_column(table, c) => format!("{} COLLATE \"C\"", quote_identifier(c)),
            _ => quote_identifier(c),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let partial = decl.predicate_sql()?.map(|sql| format!(" WHERE {sql}")).unwrap_or_default();
    Ok(format!(
        "CREATE {unique}INDEX IF NOT EXISTS {} ON {} ({cols}){partial}",
        quote_identifier(&decl.name),
        quote_identifier(&decl.table)
    ))
}
