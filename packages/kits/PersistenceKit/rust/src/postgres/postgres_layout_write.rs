use super::*;

pub fn postgres_layout_write<T>(
    storage: &PostgresStorage,
    body: impl FnOnce(&mut Client) -> StorageResult<T>,
) -> StorageResult<T> {
    let _eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    let mut conn = storage.checkout()?;
    with_estate_lock(&mut conn, |conn| {
        let client = conn.get_mut();
        note_statement("BEGIN");
        client.batch_execute("BEGIN").map_err(|e| map_pg_err(e, "layout begin"))?;
        let result = body(client).and_then(|value| {
            note_statement("COMMIT");
            client.batch_execute("COMMIT").map_err(|e| map_pg_err(e, "layout commit"))?;
            Ok(value)
        });
        if result.is_err() && client.batch_execute("ROLLBACK").is_err() {
            conn.discard_in_place();
        }
        result
    })
    .map_err(|e| e.redacted(&storage.pool.secret_forms))
}
