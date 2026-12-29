//! The `CREATE INDEX` statement for an index declaration.

use super::*;

/// `CREATE [UNIQUE] INDEX IF NOT EXISTS`, with a `WHERE` clause for a
/// partial index (`IndexDeclaration::predicate_sql`).
pub(super) fn create_index_sql(decl: &IndexDeclaration) -> Result<String, StorageError> {
    let unique = if decl.unique { "UNIQUE " } else { "" };
    let cols = decl
        .columns
        .iter()
        .map(|c| quote_identifier(c))
        .collect::<Vec<_>>()
        .join(", ");
    let partial = decl.predicate_sql()?.map(|sql| format!(" WHERE {sql}")).unwrap_or_default();
    Ok(format!(
        "CREATE {unique}INDEX IF NOT EXISTS {} ON {} ({cols}){partial}",
        quote_identifier(&decl.name),
        quote_identifier(&decl.table)
    ))
}
