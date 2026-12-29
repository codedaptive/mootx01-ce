use super::*;

pub(super) fn sqlite_batch(conn: &Connection, sql: &str) -> StorageResult<()> {
    conn.execute_batch(sql).map_err(|e| StorageError::BackendError { underlying: format!("ddl: {e}") })
}

pub(super) fn apply_schema(inner: &mut Inner, schema: &SchemaDeclaration) -> StorageResult<()> {
    let new_store = has_no_tables(&inner.conn)?;
    let stored = if new_store { None } else { sqlite_ledger_row_version(&inner.conn, &schema.kit_id)? };
    crate::storage_layout::refuse_kit_version_conflict(schema, stored, || {
        Ok(!new_store && declared_table_exists(&inner.conn, schema)?)
    })?;
    match stored {
        Some(version) => crate::storage_layout::require_declared_kit_version(schema, version)?,
        None => in_one_level(inner, |conn| {
            if new_store {
                create_current_storage_layout(conn)?;
            }
            sqlite_tables(conn, schema)?;
            record_ledger_version(conn, &schema.kit_id, schema.version)?;
            sqlite_indices(conn, schema)
        })?,
    }
    register_table_declarations(inner, schema, true);
    Ok(())
}
