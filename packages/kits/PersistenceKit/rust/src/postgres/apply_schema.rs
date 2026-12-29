use super::*;

pub(super) const ESTATE_OPEN_LOCK_KEY: i64 = 0x6d6f_6f74_6f70_656e;

pub(super) fn apply_schema(
    conn: &mut PooledClient,
    schema_store: &Mutex<SharedSchema>,
    schema: &SchemaDeclaration,
) -> StorageResult<()> {
    with_estate_lock(conn, |conn| {
        let new_store = refuse_old_storage_layout(conn.get_mut())?;
        apply_schema_locked(conn, schema_store, schema, new_store)
    })
}

pub(super) fn with_estate_lock<T>(
    conn: &mut PooledClient,
    body: impl FnOnce(&mut PooledClient) -> StorageResult<T>,
) -> StorageResult<T> {
    let lock = format!("SELECT pg_advisory_lock({ESTATE_OPEN_LOCK_KEY})");
    note_statement(&lock);
    conn.get_mut()
        .batch_execute(&lock)
        .map_err(|e| StorageError::BackendError {
            underlying: format!("ddl lock: {}", pg_err_text(&e)),
        })?;
    let result = body(conn);
    if let Some(client) = conn.client.as_mut() {
        if client
            .batch_execute(&format!("SELECT pg_advisory_unlock({ESTATE_OPEN_LOCK_KEY})"))
            .is_err()
        {
            conn.discard_in_place();
        }
    }
    result
}
