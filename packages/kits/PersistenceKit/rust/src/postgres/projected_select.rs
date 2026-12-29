//! The whole-row and projected SELECT statements the row stores share.

use super::*;

/// The SELECT list for a whole-row read of `table`: its declared columns and
/// generated columns, quoted, or `*` when no declaration names the table.
/// Selecting the declared columns keeps a physical column the declaration
/// does not carry (one an older binary left, or a newer one added) out of the
/// read, where the strict reader would fail on it.
pub(super) fn declared_select_list(schema: Option<&SchemaDeclaration>, table: &str) -> String {
    let Some(decl) = schema.and_then(|s| s.tables.iter().find(|t| t.name == table)) else {
        return "*".to_string();
    };
    decl.columns
        .iter()
        .map(|c| &c.name)
        .chain(decl.generated_columns.iter().map(|g| &g.name))
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The whole-row SELECT the pooled and transaction-scoped row stores share
/// for `query` and `query_skip_corrupt`: the declared select list, the
/// compiled predicate with its binds, ORDER BY, LIMIT and OFFSET. The caller
/// validates the table name first.
pub(super) fn full_row_select(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    predicate: Option<&StoragePredicate>,
    order_by: &[OrderClause],
    limit: Option<usize>,
    offset: Option<usize>,
) -> StorageResult<(String, Vec<TypedValue>)> {
    select_sql(schema, &declared_select_list(schema, table), table, predicate, order_by, limit, offset)
}

/// The projected SELECT the pooled and transaction-scoped row stores share
/// for `query_projected` and `query_projected_skip_corrupt`: the named
/// columns only, so an omitted column (notably the content blob) is never
/// read off disk, the no-blob recall path's I/O win. Returns the SQL, its
/// binds, and whether the key-identifier column was added. The caller runs
/// `check_projected_read` first (safe identifiers, every column declared), so
/// the only name added here that the check did not see is the store's own keyID.
///
/// Key-identifier augmentation: `decrypted_for_read` cannot open a sealed
/// value without the row's keyID, and a caller's projection has no reason to
/// know that. When the projection reads a protected column on an encrypting
/// estate but omits keyID, it is selected anyway and `decode_rows` strips it,
/// so the caller's projection contract is unchanged.
///
/// ORDER BY uses `COLLATE "C"` for declared or generated text columns, ordering
/// stored bytes (ciphertext in Mode 2) independently of the database collation,
/// matching InMemory I-26 and SQLite BINARY for plaintext in a UTF8 database.
/// Other terms are unchanged because
/// PostgreSQL refuses COLLATE on non-collatable types. A default-collation index
/// does not serve a `COLLATE "C"` ORDER BY.
pub(super) fn projected_select(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    columns: &[&str],
    encryption_config: &EstateEncryptionConfig,
    predicate: Option<&StoragePredicate>,
    order_by: &[OrderClause],
    limit: Option<usize>,
    offset: Option<usize>,
) -> StorageResult<(String, Vec<TypedValue>, bool)> {
    let injected_key_id = projection_needs_key_id(table, columns, encryption_config);
    let select_list = columns
        .iter()
        .copied()
        .chain(injected_key_id.then_some(KEY_ID_COL))
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let (sql, binds) = select_sql(schema, &select_list, table, predicate, order_by, limit, offset)?;
    Ok((sql, binds, injected_key_id))
}
