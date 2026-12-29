use super::*;

pub fn sqlite_layout_write<T>(
    storage: &SqliteStorage,
    step: &str,
    body: impl FnOnce(&Connection) -> StorageResult<T>,
) -> StorageResult<T> {
    let _eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    let _turn = storage.tx_coord.write_turn();
    let mut inner = storage.inner.lock().map_err(|_| StorageError::BackendError {
        underlying: format!("{step}: the connection lock is poisoned"),
    })?;
    inner.require_activated(step)?;
    inner.run_write(|inner| in_one_level(inner, body))
}
