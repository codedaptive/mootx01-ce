use super::*;

pub(super) fn apply_schema_locked(
    conn: &mut PooledClient,
    schema_store: &Mutex<SharedSchema>,
    schema: &SchemaDeclaration,
    new_store: bool,
) -> StorageResult<()> {
    let stored = if new_store {
        None
    } else {
        meta_row_version(conn.get_mut(), &format!("schema_version:{}", schema.kit_id))?
    };
    crate::storage_layout::refuse_kit_version_conflict(schema, stored, || {
        Ok(!new_store && declared_table_exists(conn.get_mut(), schema)?)
    })?;
    match stored {
        Some(version) => crate::storage_layout::require_declared_kit_version(schema, version)?,
        None => postgres_level(conn, |client| {
            if new_store {
                for ddl in [META_TABLE, AUDIT_TABLE, AUDIT_INDEX, AUDIT_CHRONO_INDEX, BLOB_TABLE] {
                    postgres_batch(client, ddl)?;
                }
                ensure_reject_mutation_fn(client)?;
                stamp_storage_layout(client)?;
            }
            postgres_tables(client, schema)?;
            record_kit_version(client, &schema.kit_id, schema.version)?;
            postgres_indices(client, schema)
        })?,
    }
    merge_declarations(&mut schema_store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).schema, schema);
    Ok(())
}

pub(super) fn postgres_level(
    conn: &mut PooledClient,
    body: impl FnOnce(&mut Client) -> StorageResult<()>,
) -> StorageResult<()> {
    let client = conn.get_mut();
    postgres_batch(client, "BEGIN")?;
    let result = body(client).and_then(|_| postgres_batch(client, "COMMIT"));
    if result.is_err() && client.batch_execute("ROLLBACK").is_err() {
        conn.discard_in_place();
    }
    result
}

pub(super) fn postgres_batch(client: &mut Client, sql: &str) -> StorageResult<()> {
    client.batch_execute(sql).map_err(|e| StorageError::BackendError {
        underlying: format!("ddl: {}", pg_err_text(&e)),
    })
}
