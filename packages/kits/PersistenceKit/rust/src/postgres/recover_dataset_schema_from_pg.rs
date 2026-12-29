//! `recover_dataset_schema_from_pg`: a dataset's schema read back from the catalog.

use super::*;

/// Derive a `DatasetSchema` from the Postgres catalog for the given table.
///
/// Called by `query_rows` and `column_stats` when the in-process schema
/// cache is empty — e.g. after a process restart where `create_dataset` was
/// not re-called. Queries `information_schema.columns` for user columns
/// (excluding the synthetic `__ds_pk` identity column), then
/// `information_schema.key_column_usage` for the declared PRIMARY KEY column.
///
/// Fail-closed semantics:
/// - Returns `BackendError` if the table has no columns (table does not exist).
/// - Returns `BackendError` if any column has an unrecognised `data_type` string
///   (signals a schema mismatch; we never emit unknown type strings ourselves).
/// - SQL errors propagate as `BackendError`.
///
/// The derived schema is identical to the schema that `create_dataset` would
/// have cached, with the caveat that Bitmap/Hlc → Int and Fingerprint → Blob
/// (see the `pg_type_to_column_type` mapping-limits comment in `pg_dataset_types.rs`).
pub(super) fn recover_dataset_schema_from_pg(
    pool: &Arc<Pool>,
    table_name: &str,
) -> StorageResult<DatasetSchema> {
    let mut conn = pool.checkout()?;
    let client = conn.get_mut();

    // Step 1 — fetch ordered user columns, excluding the synthetic PK column.
    // `current_schema()` scopes the query to the estate schema
    // (ESTATE_SCHEMA_NAME, first on the pinned search_path), so a same-named
    // table in another schema of the database is never read.
    let col_rows = client
        .query(
            "SELECT column_name, data_type, is_nullable \
             FROM information_schema.columns \
             WHERE table_schema = current_schema() \
               AND table_name = $1 \
               AND column_name != '__ds_pk' \
             ORDER BY ordinal_position",
            &[&table_name],
        )
        .map_err(|e| StorageError::BackendError {
            underlying: format!("recover_dataset_schema: column query failed for {:?}: {}", table_name, e),
        })?;

    if col_rows.is_empty() {
        return Err(StorageError::BackendError {
            underlying: format!(
                "recover_dataset_schema: table {:?} not found or has no user columns",
                table_name
            ),
        });
    }

    let mut columns: Vec<ColumnDeclaration> = Vec::with_capacity(col_rows.len());
    for row in &col_rows {
        let name: String = row.get(0);
        let data_type: String = row.get(1);
        let is_nullable: String = row.get(2);

        let col_type = pg_type_to_column_type(&data_type).ok_or_else(|| StorageError::BackendError {
            underlying: format!(
                "recover_dataset_schema: unrecognised data_type {:?} for column {:?} in {:?}",
                data_type, name, table_name
            ),
        })?;

        let decl = if is_nullable == "YES" {
            ColumnDeclaration::new(name, col_type).nullable()
        } else {
            ColumnDeclaration::new(name, col_type)
        };
        columns.push(decl);
    }

    // Step 2 — recover the declared PRIMARY KEY column, if any.
    // If the PK column is `__ds_pk` it was the synthetic identity key
    // (`DatasetSchema.primary_key_column == None`), so we set `None`.
    // Any other PK column name is the user-declared key.
    let pk_rows = client
        .query(
            "SELECT kcu.column_name \
             FROM information_schema.table_constraints tc \
             JOIN information_schema.key_column_usage kcu \
               ON tc.constraint_name = kcu.constraint_name \
              AND tc.table_schema    = kcu.table_schema \
             WHERE tc.constraint_type = 'PRIMARY KEY' \
               AND tc.table_schema    = current_schema() \
               AND tc.table_name      = $1",
            &[&table_name],
        )
        .map_err(|e| StorageError::BackendError {
            underlying: format!("recover_dataset_schema: PK query failed for {:?}: {}", table_name, e),
        })?;

    let primary_key_column: Option<String> = pk_rows.first().and_then(|row| {
        let pk_col: String = row.get(0);
        // Synthetic key → treat as None (schema has no declared PK).
        if pk_col == "__ds_pk" { None } else { Some(pk_col) }
    });

    Ok(DatasetSchema { columns, primary_key_column })
}
